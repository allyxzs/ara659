//! Núcleo do Etiquetador Automático: lê o conteúdo de texto local,
//! extrai temas e palavras-chave, propõe etiquetas com justificativa
//! (quais termos apareceram e quantas vezes) e aprende com o
//! glossário do usuário — inclusive com etiquetas confirmadas por
//! ele, que viram termos novos no glossário sugerido.
//!
//! Tudo determinístico e offline: léxico de temas embutido +
//! glossário do usuário (peso maior, porque é a palavra dele).
//! Nenhum texto sai da máquina; segredos em nomes/trechos são
//! mascarados (••••) antes de qualquer saída.

use crate::json;
use std::collections::BTreeMap;

pub const VERSAO: &str = "1.0.0";

/// Léxico de temas embutido: etiqueta -> termos-gatilho (já
/// normalizados, sem acento). É ponto de partida, não verdade: o
/// glossário do usuário pode criar etiquetas novas e reforçar estas.
pub const TEMAS: &[(&str, &[&str])] = &[
    (
        "financas",
        &[
            "boleto", "fatura", "pagamento", "banco", "juros", "vencimento", "parcela",
            "orcamento", "imposto", "salario", "conta", "pix", "cartao", "emprestimo",
        ],
    ),
    (
        "casa",
        &[
            "aluguel", "condominio", "reforma", "cozinha", "encanamento", "mudanca",
            "imovel", "quintal", "telhado", "pintura",
        ],
    ),
    (
        "trabalho",
        &[
            "reuniao", "projeto", "relatorio", "cliente", "prazo", "equipe", "contrato",
            "proposta", "apresentacao", "entrega",
        ],
    ),
    (
        "tecnologia",
        &[
            "codigo", "servidor", "software", "computador", "rede", "backup", "programa",
            "sistema", "dados", "aplicativo",
        ],
    ),
    (
        "viagem",
        &[
            "voo", "hotel", "passagem", "roteiro", "praia", "aeroporto", "reserva",
            "bagagem", "passeio", "estrada",
        ],
    ),
    (
        "estudos",
        &[
            "aula", "prova", "curso", "livro", "exercicio", "professor", "escola",
            "leitura", "resumo", "biblioteca",
        ],
    ),
    (
        "saude",
        &[
            "consulta", "exame", "medico", "receita", "farmacia", "vacina", "treino",
            "dieta", "sono", "clinica",
        ],
    ),
    (
        "familia",
        &[
            "aniversario", "festa", "mae", "pai", "filho", "filha", "casamento", "bebe",
            "domingo", "almoco",
        ],
    ),
];

/// Palavras vazias do português: nunca viram palavra-chave.
const VAZIAS: &[&str] = &[
    "para", "com", "sem", "que", "uma", "uns", "umas", "dos", "das", "pelo", "pela",
    "pelos", "pelas", "esse", "essa", "este", "esta", "isso", "isto", "como", "mais",
    "mas", "foi", "ser", "sao", "estao", "era", "tem", "tinha", "sobre", "entre",
    "depois", "antes", "quando", "onde", "muito", "muita", "tambem", "ainda", "ja",
    "nao", "sim", "seu", "sua", "seus", "suas", "meu", "minha", "nosso", "nossa",
    "ele", "ela", "eles", "elas", "voce", "voces", "porque", "pois", "entao", "assim",
    "cada", "todo", "toda", "todos", "todas", "outro", "outra", "mesmo", "mesma",
    "hoje", "amanha", "ontem", "aqui", "ali", "la", "vez", "dia", "dias", "ano",
    "anos", "mes", "meses", "vezes", "coisa", "coisas", "fazer", "feito", "pode",
    "podem", "deve", "devem", "vai", "vou", "era", "sendo", "ter", "haver",
];

#[derive(Debug, Clone, PartialEq)]
pub struct Arquivo {
    pub nome: String,
    pub texto: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Etiqueta {
    pub nome: String,
    /// Pontos: ocorrências ponderadas (léxico = 2, glossário = 3,
    /// palavra-chave repetida = frequência).
    pub pontos: u32,
    /// 0..=98, fórmula documentada em `confianca`.
    pub confianca: u32,
    /// "tema" (léxico), "glossario" (termos do usuário) ou
    /// "palavra-chave" (termo repetido fora dos léxicos).
    pub fonte: String,
    /// (termo, ocorrências) que justificaram a etiqueta.
    pub termos: Vec<(String, u32)>,
    pub justificativa: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FichaArquivo {
    pub nome: String,
    pub palavras: usize,
    pub etiquetas: Vec<Etiqueta>,
    pub palavras_chave: Vec<(String, u32)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Analise {
    pub fichas: Vec<FichaArquivo>,
    /// etiqueta -> nº de arquivos que a receberam (ordenado).
    pub por_etiqueta: Vec<(String, usize)>,
    pub total_etiquetas: usize,
    pub sem_etiqueta: usize,
    /// Glossário depois de aprender com as confirmações do usuário.
    pub glossario_aprendido: BTreeMap<String, Vec<String>>,
    pub termos_aprendidos: usize,
}

/// Minúsculas + dobra de acentos, para "Reunião" casar com "reuniao".
pub fn normalizar(s: &str) -> String {
    s.chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            outro => outro,
        })
        .collect()
}

/// Tokens normalizados com pelo menos 3 letras/dígitos.
pub fn tokens(texto: &str) -> Vec<String> {
    normalizar(texto)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| t.chars().count() >= 3)
        .map(|t| t.to_string())
        .collect()
}

fn frequencias(texto: &str) -> BTreeMap<String, u32> {
    let mut freq = BTreeMap::new();
    for t in tokens(texto) {
        *freq.entry(t).or_insert(0) += 1;
    }
    freq
}

/// Palavras-chave: termos frequentes (≥4 letras, fora das vazias),
/// ordenadas por frequência e depois alfabeticamente. Determinístico.
pub fn palavras_chave(freq: &BTreeMap<String, u32>, limite: usize) -> Vec<(String, u32)> {
    let mut lista: Vec<(String, u32)> = freq
        .iter()
        .filter(|(t, _)| t.chars().count() >= 4 && !VAZIAS.contains(&t.as_str()))
        .map(|(t, n)| (t.clone(), *n))
        .collect();
    lista.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    lista.truncate(limite);
    lista
}

/// Confiança explicável: cresce com os pontos e satura em 98 —
/// etiqueta automática nunca é certeza absoluta.
pub fn confianca(pontos: u32) -> u32 {
    (35 + 9 * pontos).min(98)
}

/// Mascara segredos óbvios (token=…, senha=…, Bearer …, números
/// longos) em qualquer texto que vá para a saída.
pub fn mascarar(s: &str) -> String {
    let mut out = String::new();
    for palavra in s.split_inclusive(|c: char| c.is_whitespace()) {
        let limpa = palavra.trim_end();
        let resto = &palavra[limpa.len()..];
        let minuscula = normalizar(limpa);
        let eh_segredo = ["token=", "senha=", "password=", "chave=", "secret=", "api_key="]
            .iter()
            .any(|p| minuscula.contains(p));
        let digitos = limpa.chars().filter(|c| c.is_ascii_digit()).count();
        if eh_segredo {
            if let Some(pos) = limpa.find('=') {
                out.push_str(&limpa[..=pos]);
                out.push_str("••••");
            } else {
                out.push_str("••••");
            }
        } else if digitos >= 9 && limpa.chars().all(|c| c.is_ascii_digit() || ".-/()".contains(c)) {
            let ultimos: String = limpa
                .chars()
                .filter(|c| c.is_ascii_digit())
                .skip(digitos.saturating_sub(4))
                .collect();
            out.push_str(&format!("••••{ultimos}"));
        } else {
            out.push_str(limpa);
        }
        out.push_str(resto);
    }
    out
}

fn justificar(fonte: &str, termos: &[(String, u32)]) -> String {
    let partes: Vec<String> = termos
        .iter()
        .map(|(t, n)| {
            if *n > 1 {
                format!("“{t}” ×{n}")
            } else {
                format!("“{t}”")
            }
        })
        .collect();
    match fonte {
        "glossario" => format!("termos do seu glossário no conteúdo: {}", partes.join(", ")),
        "palavra-chave" => format!("palavra repetida no conteúdo: {}", partes.join(", ")),
        _ => format!("termos do tema no conteúdo: {}", partes.join(", ")),
    }
}

/// Etiqueta um arquivo pelo conteúdo. `glossario` é o do usuário:
/// etiqueta -> termos dele (peso 3, maior que o léxico = 2).
pub fn etiquetar(arquivo: &Arquivo, glossario: &BTreeMap<String, Vec<String>>) -> FichaArquivo {
    let freq = frequencias(&arquivo.texto);
    let total_palavras = tokens(&arquivo.texto).len();
    let mut etiquetas: Vec<Etiqueta> = Vec::new();
    let mut termos_cobertos: Vec<String> = Vec::new();

    // 1) Glossário do usuário primeiro: a palavra dele manda.
    for (nome, termos) in glossario {
        let achados: Vec<(String, u32)> = termos
            .iter()
            .filter_map(|t| {
                let chave = normalizar(t);
                freq.get(&chave).map(|n| (chave, *n))
            })
            .collect();
        if achados.is_empty() {
            continue;
        }
        let pontos: u32 = achados.iter().map(|(_, n)| 3 * n).sum();
        termos_cobertos.extend(achados.iter().map(|(t, _)| t.clone()));
        etiquetas.push(Etiqueta {
            nome: nome.clone(),
            pontos,
            confianca: confianca(pontos),
            fonte: "glossario".to_string(),
            justificativa: justificar("glossario", &achados),
            termos: achados,
        });
    }

    // 2) Temas do léxico embutido.
    for (nome, termos) in TEMAS {
        if etiquetas.iter().any(|e| e.nome == *nome) {
            continue; // glossário já cobriu esta etiqueta
        }
        let achados: Vec<(String, u32)> = termos
            .iter()
            .filter_map(|t| freq.get(*t).map(|n| (t.to_string(), *n)))
            .collect();
        if achados.is_empty() {
            continue;
        }
        let pontos: u32 = achados.iter().map(|(_, n)| 2 * n).sum();
        termos_cobertos.extend(achados.iter().map(|(t, _)| t.clone()));
        etiquetas.push(Etiqueta {
            nome: nome.to_string(),
            pontos,
            confianca: confianca(pontos),
            fonte: "tema".to_string(),
            justificativa: justificar("tema", &achados),
            termos: achados,
        });
    }

    // 3) Palavra-chave forte fora dos léxicos também vira etiqueta:
    // é o conteúdo falando, mesmo sem tema conhecido.
    let chaves = palavras_chave(&freq, 5);
    for (termo, n) in &chaves {
        if *n >= 3 && !termos_cobertos.contains(termo) {
            let achados = vec![(termo.clone(), *n)];
            etiquetas.push(Etiqueta {
                nome: termo.clone(),
                pontos: *n,
                confianca: confianca(*n),
                fonte: "palavra-chave".to_string(),
                justificativa: justificar("palavra-chave", &achados),
                termos: achados,
            });
        }
    }

    etiquetas.sort_by(|a, b| b.pontos.cmp(&a.pontos).then_with(|| a.nome.cmp(&b.nome)));
    etiquetas.truncate(4);
    FichaArquivo {
        nome: mascarar(&arquivo.nome),
        palavras: total_palavras,
        etiquetas,
        palavras_chave: chaves,
    }
}

/// Aprende com etiquetas confirmadas pelo usuário: as palavras-chave
/// frequentes (≥2) dos arquivos confirmados entram como termos da
/// etiqueta no glossário sugerido. Devolve (glossário novo, nº de
/// termos aprendidos). Nada é gravado sem o usuário mandar.
pub fn aprender(
    arquivos: &[Arquivo],
    glossario: &BTreeMap<String, Vec<String>>,
    confirmadas: &BTreeMap<String, Vec<String>>,
) -> (BTreeMap<String, Vec<String>>, usize) {
    let mut novo: BTreeMap<String, Vec<String>> = glossario
        .iter()
        .map(|(k, v)| {
            let mut termos: Vec<String> = v.iter().map(|t| normalizar(t)).collect();
            termos.sort();
            termos.dedup();
            (k.clone(), termos)
        })
        .collect();
    let mut aprendidos = 0usize;
    for arquivo in arquivos {
        let Some(etiquetas) = confirmadas.get(&arquivo.nome) else {
            continue;
        };
        let freq = frequencias(&arquivo.texto);
        let candidatas: Vec<String> = palavras_chave(&freq, 8)
            .into_iter()
            .filter(|(_, n)| *n >= 2)
            .map(|(t, _)| t)
            .collect();
        for etiqueta in etiquetas {
            let termos = novo.entry(etiqueta.clone()).or_default();
            for candidata in &candidatas {
                if !termos.contains(candidata) {
                    termos.push(candidata.clone());
                    aprendidos += 1;
                }
            }
            termos.sort();
            termos.dedup();
        }
    }
    (novo, aprendidos)
}

/// Análise completa: etiqueta todos, resume por etiqueta e aprende.
pub fn analisar(
    arquivos: &[Arquivo],
    glossario: &BTreeMap<String, Vec<String>>,
    confirmadas: &BTreeMap<String, Vec<String>>,
) -> Analise {
    let fichas: Vec<FichaArquivo> = arquivos.iter().map(|a| etiquetar(a, glossario)).collect();
    let mut contagem: BTreeMap<String, usize> = BTreeMap::new();
    let mut total = 0usize;
    let mut sem = 0usize;
    for ficha in &fichas {
        if ficha.etiquetas.is_empty() {
            sem += 1;
        }
        for e in &ficha.etiquetas {
            *contagem.entry(e.nome.clone()).or_insert(0) += 1;
            total += 1;
        }
    }
    let mut por_etiqueta: Vec<(String, usize)> = contagem.into_iter().collect();
    por_etiqueta.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let (glossario_aprendido, termos_aprendidos) = aprender(arquivos, glossario, confirmadas);
    Analise {
        fichas,
        por_etiqueta,
        total_etiquetas: total,
        sem_etiqueta: sem,
        glossario_aprendido,
        termos_aprendidos,
    }
}

/// Lê a entrada JSON: {"arquivos":[{"nome","texto"}],
/// "glossario":{"etiqueta":["termo"]},
/// "confirmadas":{"arquivo.txt":["etiqueta"]}} (glossário e
/// confirmadas opcionais).
pub fn ler_entrada(
    documento: &str,
) -> Result<
    (
        Vec<Arquivo>,
        BTreeMap<String, Vec<String>>,
        BTreeMap<String, Vec<String>>,
    ),
    String,
> {
    let raiz = json::parse(documento)?;
    let lista = raiz
        .campo("arquivos")
        .and_then(|v| v.lista())
        .ok_or("entrada precisa de \"arquivos\": [{\"nome\":…,\"texto\":…}]")?;
    let mut arquivos = Vec::new();
    for (i, item) in lista.iter().enumerate() {
        let nome = item
            .campo("nome")
            .and_then(|v| v.texto())
            .ok_or_else(|| format!("arquivos[{i}] sem \"nome\""))?;
        let texto = item
            .campo("texto")
            .and_then(|v| v.texto())
            .ok_or_else(|| format!("arquivos[{i}] ({nome}) sem \"texto\""))?;
        arquivos.push(Arquivo {
            nome: nome.to_string(),
            texto: texto.to_string(),
        });
    }
    if arquivos.is_empty() {
        return Err("nenhum arquivo na entrada".to_string());
    }
    let ler_mapa = |campo: &str| -> Result<BTreeMap<String, Vec<String>>, String> {
        let mut mapa = BTreeMap::new();
        if let Some(obj) = raiz.campo(campo) {
            let obj = obj
                .objeto()
                .ok_or_else(|| format!("\"{campo}\" precisa ser um objeto"))?;
            for (chave, valor) in obj {
                let termos = valor
                    .lista()
                    .ok_or_else(|| format!("\"{campo}\".\"{chave}\" precisa ser uma lista"))?;
                let mut lista = Vec::new();
                for t in termos {
                    lista.push(
                        t.texto()
                            .ok_or_else(|| format!("termo não textual em \"{campo}\".\"{chave}\""))?
                            .to_string(),
                    );
                }
                mapa.insert(chave.clone(), lista);
            }
        }
        Ok(mapa)
    };
    Ok((arquivos, ler_mapa("glossario")?, ler_mapa("confirmadas")?))
}

fn etiqueta_json(e: &Etiqueta) -> String {
    let termos: Vec<String> = e
        .termos
        .iter()
        .map(|(t, n)| format!("{{\"termo\":{},\"ocorrencias\":{n}}}", json::texto(t)))
        .collect();
    format!(
        "{{\"nome\":{},\"pontos\":{},\"confianca\":{},\"fonte\":{},\"termos\":[{}],\"justificativa\":{}}}",
        json::texto(&e.nome),
        e.pontos,
        e.confianca,
        json::texto(&e.fonte),
        termos.join(","),
        json::texto(&e.justificativa)
    )
}

/// Serializa a análise em JSON (saída da CLI e da API).
pub fn analise_json(analise: &Analise, simulacao: bool) -> String {
    let fichas: Vec<String> = analise
        .fichas
        .iter()
        .map(|f| {
            let etiquetas: Vec<String> = f.etiquetas.iter().map(etiqueta_json).collect();
            let chaves: Vec<String> = f
                .palavras_chave
                .iter()
                .map(|(t, n)| format!("{{\"termo\":{},\"ocorrencias\":{n}}}", json::texto(t)))
                .collect();
            format!(
                "{{\"nome\":{},\"palavras\":{},\"etiquetas\":[{}],\"palavras_chave\":[{}]}}",
                json::texto(&f.nome),
                f.palavras,
                etiquetas.join(","),
                chaves.join(",")
            )
        })
        .collect();
    let por_etiqueta: Vec<String> = analise
        .por_etiqueta
        .iter()
        .map(|(nome, n)| format!("{{\"etiqueta\":{},\"arquivos\":{n}}}", json::texto(nome)))
        .collect();
    let glossario: Vec<String> = analise
        .glossario_aprendido
        .iter()
        .map(|(nome, termos)| {
            let lista: Vec<String> = termos.iter().map(|t| json::texto(t)).collect();
            format!("{}:[{}]", json::texto(nome), lista.join(","))
        })
        .collect();
    format!(
        "{{\"agente\":\"ara659\",\"simulacao_local\":{simulacao},\"total_arquivos\":{},\
         \"total_etiquetas\":{},\"sem_etiqueta\":{},\"termos_aprendidos\":{},\
         \"por_etiqueta\":[{}],\"arquivos\":[{}],\"glossario_aprendido\":{{{}}}}}",
        analise.fichas.len(),
        analise.total_etiquetas,
        analise.sem_etiqueta,
        analise.termos_aprendidos,
        por_etiqueta.join(","),
        fichas.join(","),
        glossario.join(",")
    )
}

/// Etiqueta a partir do documento JSON de entrada (CLI e POST).
pub fn etiquetar_documento(documento: &str) -> Result<String, String> {
    let (arquivos, glossario, confirmadas) = ler_entrada(documento)?;
    Ok(analise_json(
        &analisar(&arquivos, &glossario, &confirmadas),
        false,
    ))
}

/// Só o glossário depois de aprender (comando `glossario`).
pub fn glossario_documento(documento: &str) -> Result<String, String> {
    let (arquivos, glossario, confirmadas) = ler_entrada(documento)?;
    let (aprendido, n) = aprender(&arquivos, &glossario, &confirmadas);
    let partes: Vec<String> = aprendido
        .iter()
        .map(|(nome, termos)| {
            let lista: Vec<String> = termos.iter().map(|t| json::texto(t)).collect();
            format!("{}:[{}]", json::texto(nome), lista.join(","))
        })
        .collect();
    Ok(format!(
        "{{\"termos_aprendidos\":{n},\"glossario\":{{{}}}}}",
        partes.join(",")
    ))
}

/// Demo determinística offline: 6 arquivos fictícios fixos, nomes de
/// propósito inúteis ("documento1.txt") para provar que a etiqueta
/// vem do conteúdo. Data de referência fixa: 2026-12-15.
pub fn demo_arquivos() -> (Vec<Arquivo>, BTreeMap<String, Vec<String>>, BTreeMap<String, Vec<String>>) {
    let arquivos = vec![
        Arquivo {
            nome: "documento1.txt".into(),
            texto: "Boleto da conta de luz com vencimento dia 20. O pagamento da fatura \
                    pode ser feito no banco ou por pix. Guarde o boleto pago junto das \
                    outras contas do mes."
                .into(),
        },
        Arquivo {
            nome: "anotacoes.txt".into(),
            texto: "Reuniao com a equipe na segunda: relatorio do projeto, prazo da \
                    entrega e proposta para o cliente. A apresentacao do projeto ficou \
                    para sexta."
                .into(),
        },
        Arquivo {
            nome: "lista.txt".into(),
            texto: "Roteiro da viagem: voo cedo, hotel perto da praia, reserva do \
                    passeio de barco e bagagem leve. Na volta, estrada ate o aeroporto."
                .into(),
        },
        Arquivo {
            nome: "rascunho.txt".into(),
            texto: "O agente novo le o repositorio, roda os testes e publica o agente \
                    com interface propria. Cada agente da familia guarda o codigo no \
                    repositorio dele."
                .into(),
        },
        Arquivo {
            nome: "notas.txt".into(),
            texto: "Consulta marcada, exame de sangue antes da consulta e receita \
                    renovada na farmacia. Treino leve e sono em dia, disse o medico."
                .into(),
        },
        Arquivo {
            nome: "solto.txt".into(),
            texto: "Lembrete rapido sem assunto definido, so para nao esquecer de \
                    olhar depois com calma."
                .into(),
        },
    ];
    let mut glossario = BTreeMap::new();
    glossario.insert(
        "projeto-ara".to_string(),
        vec!["agente".to_string(), "repositorio".to_string()],
    );
    let mut confirmadas = BTreeMap::new();
    confirmadas.insert("documento1.txt".to_string(), vec!["financas".to_string()]);
    (arquivos, glossario, confirmadas)
}

pub fn demo() -> String {
    let (arquivos, glossario, confirmadas) = demo_arquivos();
    analise_json(&analisar(&arquivos, &glossario, &confirmadas), true)
}
