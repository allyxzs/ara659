use ara659::{grafico, json, nucleo};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpStream;

fn arquivo(nome: &str, texto: &str) -> nucleo::Arquivo {
    nucleo::Arquivo {
        nome: nome.to_string(),
        texto: texto.to_string(),
    }
}

#[test]
fn demo_valores_conferidos() {
    let d = nucleo::demo();
    assert!(d.contains("\"total_arquivos\":6"), "{d}");
    assert!(d.contains("\"total_etiquetas\":6"), "{d}");
    assert!(d.contains("\"sem_etiqueta\":1"), "{d}");
    assert!(d.contains("\"termos_aprendidos\":1"), "{d}");
    assert!(d.contains("\"simulacao_local\":true"), "{d}");
    // nomes inúteis, etiquetas pelo conteúdo:
    assert!(d.contains("\"nome\":\"documento1.txt\""), "{d}");
    for etiqueta in ["financas", "trabalho", "viagem", "projeto-ara", "saude", "tecnologia"] {
        assert!(d.contains(&format!("\"nome\":\"{etiqueta}\"")), "{etiqueta}: {d}");
    }
}

#[test]
fn etiqueta_pelo_conteudo_com_justificativa() {
    let ficha = nucleo::etiquetar(
        &arquivo("x.txt", "boleto boleto fatura vencimento pagamento"),
        &BTreeMap::new(),
    );
    let top = &ficha.etiquetas[0];
    assert_eq!(top.nome, "financas");
    assert_eq!(top.fonte, "tema");
    assert_eq!(top.pontos, 10); // 5 ocorrências × peso 2
    assert_eq!(top.confianca, 98);
    assert!(top.justificativa.contains("“boleto” ×2"), "{}", top.justificativa);
}

#[test]
fn glossario_do_usuario_pesa_mais_e_cria_etiqueta() {
    let mut glossario = BTreeMap::new();
    glossario.insert("projeto-ara".to_string(), vec!["agente".to_string()]);
    let ficha = nucleo::etiquetar(&arquivo("y.txt", "agente agente codigo"), &glossario);
    assert_eq!(ficha.etiquetas[0].nome, "projeto-ara");
    assert_eq!(ficha.etiquetas[0].fonte, "glossario");
    assert_eq!(ficha.etiquetas[0].pontos, 6); // 2 ocorrências × peso 3
    assert!(ficha
        .etiquetas
        .iter()
        .any(|e| e.nome == "tecnologia" && e.pontos == 2));
}

#[test]
fn palavra_chave_repetida_vira_etiqueta() {
    let ficha = nucleo::etiquetar(
        &arquivo("z.txt", "orquidea orquidea orquidea no vaso da varanda"),
        &BTreeMap::new(),
    );
    assert_eq!(ficha.etiquetas.len(), 1);
    assert_eq!(ficha.etiquetas[0].nome, "orquidea");
    assert_eq!(ficha.etiquetas[0].fonte, "palavra-chave");
    assert_eq!(ficha.palavras_chave[0], ("orquidea".to_string(), 3));
}

#[test]
fn acentos_e_caixa_nao_atrapalham() {
    let ficha = nucleo::etiquetar(
        &arquivo("a.txt", "REUNIÃO com a Equipe: relatório e prazo"),
        &BTreeMap::new(),
    );
    assert_eq!(ficha.etiquetas[0].nome, "trabalho");
    assert_eq!(nucleo::normalizar("Ação ÇÃÕ"), "acao cao");
}

#[test]
fn aprende_com_confirmadas_sem_apagar_glossario() {
    let arquivos = vec![arquivo(
        "documento1.txt",
        "boleto boleto fatura vencimento",
    )];
    let mut glossario = BTreeMap::new();
    glossario.insert("projeto-ara".to_string(), vec!["agente".to_string()]);
    let mut confirmadas = BTreeMap::new();
    confirmadas.insert("documento1.txt".to_string(), vec!["financas".to_string()]);
    let (novo, aprendidos) = nucleo::aprender(&arquivos, &glossario, &confirmadas);
    assert_eq!(aprendidos, 1);
    assert_eq!(novo["financas"], vec!["boleto".to_string()]);
    assert_eq!(novo["projeto-ara"], vec!["agente".to_string()]);
    // segunda rodada não aprende de novo o mesmo termo:
    let (_, de_novo) = nucleo::aprender(&arquivos, &novo, &confirmadas);
    assert_eq!(de_novo, 0);
}

#[test]
fn confianca_satura_abaixo_de_cem() {
    assert_eq!(nucleo::confianca(0), 35);
    assert_eq!(nucleo::confianca(2), 53);
    assert_eq!(nucleo::confianca(1000), 98);
}

#[test]
fn segredos_mascarados() {
    assert_eq!(nucleo::mascarar("token=abc123 ok"), "token=•••• ok");
    assert_eq!(nucleo::mascarar("senha=minhasenha"), "senha=••••");
    assert_eq!(nucleo::mascarar("doc 123.456.789-01"), "doc ••••8901");
    let ficha = nucleo::etiquetar(
        &arquivo("token=segredo.txt", "boleto fatura"),
        &BTreeMap::new(),
    );
    assert!(!ficha.nome.contains("segredo"), "{}", ficha.nome);
}

#[test]
fn entrada_json_valida_e_erros() {
    let saida = nucleo::etiquetar_documento(
        "{\"arquivos\":[{\"nome\":\"a.txt\",\"texto\":\"voo hotel praia\"}]}",
    )
    .unwrap();
    assert!(saida.contains("\"nome\":\"viagem\""), "{saida}");
    assert!(nucleo::etiquetar_documento("{}").is_err());
    assert!(nucleo::etiquetar_documento("{\"arquivos\":[]}").is_err());
    assert!(nucleo::etiquetar_documento("não é json").is_err());
    assert!(nucleo::etiquetar_documento(
        "{\"arquivos\":[{\"nome\":\"a.txt\"}]}"
    )
    .is_err());
}

#[test]
fn json_aninhado_e_escapes() {
    let v = json::parse("{\"a\":[1,\"oi \\\"mundo\\\"\",true,null],\"b\":{\"c\":2.5}}").unwrap();
    assert_eq!(v.campo("a").unwrap().lista().unwrap().len(), 4);
    assert_eq!(
        v.campo("b").unwrap().campo("c"),
        Some(&json::Valor::Numero(2.5))
    );
    assert!(json::parse("{").is_err());
    assert!(json::parse("{} sobra").is_err());
}

#[test]
fn grafico_deterministico_com_valores() {
    let g = grafico::grafico_svg();
    assert_eq!(g, grafico::grafico_svg());
    assert!(g.contains("6 arquivos"), "{g}");
    assert!(g.contains("6 etiquetas propostas"), "{g}");
    assert!(g.contains("projeto-ara"), "{g}");
}

fn pedido(porta: u16, requisicao: &str) -> String {
    let mut fluxo = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    fluxo.write_all(requisicao.as_bytes()).unwrap();
    let mut resposta = String::new();
    fluxo.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let porta = 16590u16;
    let mut filho = std::process::Command::new(env!("CARGO_BIN_EXE_ara659"))
        .args(["serve", "--porta", &porta.to_string()])
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let resultado = std::panic::catch_unwind(|| {
        // espera o servidor subir (máx. ~2s)
        let mut subiu = false;
        for _ in 0..40 {
            if TcpStream::connect(("127.0.0.1", porta)).is_ok() {
                subiu = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert!(subiu, "servidor não subiu em 127.0.0.1:{porta}");

        let health = pedido(
            porta,
            "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
        );
        assert!(health.contains("200 OK"), "{health}");
        assert!(
            health.contains("{\"ok\":true,\"agente\":\"ara659\",\"porta\":6590}"),
            "{health}"
        );

        let demo = pedido(
            porta,
            "GET /api/demo HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
        );
        assert!(demo.contains("\"total_arquivos\":6"), "{demo}");

        let corpo = "{\"arquivos\":[{\"nome\":\"a.txt\",\"texto\":\"boleto fatura vencimento\"}]}";
        let post = pedido(
            porta,
            &format!(
                "POST /api/etiquetar HTTP/1.1\r\nHost: 127.0.0.1\r\n\
                 Content-Type: application/json\r\nContent-Length: {}\r\n\
                 Connection: close\r\n\r\n{corpo}",
                corpo.len()
            ),
        );
        assert!(post.contains("\"nome\":\"financas\""), "{post}");

        let pagina = pedido(
            porta,
            "GET / HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
        );
        assert!(pagina.contains("fichário catalográfico"), "{pagina}");
        assert!(!pagina.contains("https://"), "página com CDN: {pagina}");

        let nao_achei = pedido(
            porta,
            "GET /api/nada HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
        );
        assert!(nao_achei.contains("404"), "{nao_achei}");
    });
    let _ = filho.kill();
    let _ = filho.wait();
    resultado.unwrap();
}
