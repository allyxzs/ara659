# ARA 659 — Etiquetador Automático

![Demonstração do ARA 659](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo: fichário de madeira com gavetinhas e placas de latão">

**Arquivos etiquetados pelo conteúdo, não pelo nome — um fichário
catalográfico que lê o texto, propõe etiquetas com justificativa e
aprende com o seu glossário, sem sair da sua máquina.**

O ARA 659 recebe arquivos de texto local (nome + texto em JSON) e
propõe etiquetas a partir do que está escrito dentro deles:
`documento1.txt` vira **financas** porque fala de boleto, fatura e
vencimento. Cada etiqueta vem com os termos que a justificaram e
uma confiança explicável. É uma ferramenta local e determinística
em Rust, só com a biblioteca padrão — nenhuma crate externa,
nenhuma nuvem.

## O que ele faz

- **Etiqueta pelo conteúdo** — três fontes, nesta ordem de peso:
  1. **Seu glossário** (peso 3): etiquetas e termos que você define,
     ex. `"projeto-ara": ["agente", "repositorio"]`.
  2. **Temas do léxico embutido** (peso 2): financas, casa,
     trabalho, tecnologia, viagem, estudos, saude e familia.
  3. **Palavra-chave repetida** (≥3 vezes, fora dos léxicos): o
     conteúdo falando por si, ex. um texto sobre orquídeas ganha a
     etiqueta `orquidea`.
- **Justificativa termo a termo** — cada etiqueta lista os termos
  encontrados e quantas vezes: `“boleto” ×2, “fatura”, “pix”`.
  Nada de caixa-preta.
- **Confiança explicável** — `min(98, 35 + 9 × pontos)`: cresce com
  a evidência e satura em 98%, porque etiqueta automática nunca é
  certeza absoluta.
- **Aprende do seu glossário** — ao confirmar etiquetas
  (`confirmadas`), as palavras-chave frequentes daqueles arquivos
  entram como termos novos no glossário sugerido
  (`glossario_aprendido`). Ele propõe; quem grava é você.
- **Palavras-chave** por arquivo (frequência, sem palavras vazias),
  resumo por etiqueta e contagem de arquivos sem etiqueta.
- **Segredos mascarados** — `token=••••`, `senha=••••` e números
  longos viram `••••8901` em qualquer saída.
- Acentos e caixa não atrapalham: “REUNIÃO” casa com `reuniao`.

## Formato de entrada (JSON)

```json
{"arquivos": [{"nome": "documento1.txt", "texto": "Boleto com vencimento…"}],
 "glossario": {"projeto-ara": ["agente", "repositorio"]},
 "confirmadas": {"documento1.txt": ["financas"]}}
```

`arquivos` é obrigatório; `glossario` e `confirmadas` são opcionais.
Veja `exemplo/arquivos.json`.

## Demonstração (valores conferidos)

```console
$ ./bin/ara659 demo
```

A demo embutida (simulação local com 6 arquivos fictícios de nomes
inúteis de propósito) resulta em **6 etiquetas propostas** e
**1 arquivo sem etiqueta** (`solto.txt`, sem assunto definido):

| arquivo | etiqueta | pontos | confiança | fonte |
|---|---|---|---|---|
| `documento1.txt` | financas | 16 | 98% | tema |
| `anotacoes.txt` | trabalho | 20 | 98% | tema |
| `lista.txt` | viagem | 18 | 98% | tema |
| `rascunho.txt` | projeto-ara | 15 | 98% | glossario |
| `rascunho.txt` | tecnologia | 2 | 53% | tema |
| `notas.txt` | saude | 16 | 98% | tema |

Como `documento1.txt` foi confirmado como `financas`, o fichário
aprendeu **1 termo novo** (`boleto`) para essa etiqueta no
glossário sugerido — sem apagar o `projeto-ara` que já existia.

![Interface: fichário catalográfico com gavetinhas e fichas carimbadas](assets/print.png)

![Gráfico da demo](assets/grafico.svg)

## Como rodar

Pré-requisito: Rust (cargo). Sem dependências externas.

```bash
./bin/ara659 demo                            # simulação local offline
./bin/ara659 etiquetar exemplo/arquivos.json # etiquetas em JSON
./bin/ara659 glossario exemplo/arquivos.json # glossário após aprender
./bin/ara659 grafico                         # regenera assets/grafico.svg
./bin/ara659 serve                           # http://127.0.0.1:6590
./bin/ara659 --version
```

## Interface web

`./bin/ara659 serve` sobe o fichário catalográfico em
**http://127.0.0.1:6590** (somente localhost): móvel de madeira com
uma gavetinha por etiqueta (placa de latão e puxador), fichas
pautadas com furo de argola e carimbos das etiquetas — vermelho
para tema, verde para o seu glossário, azul para palavra-chave.
Clique numa gaveta para filtrar as fichas e cole um JSON para
catalogar outros arquivos na hora.

API JSON local:

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara659","porta":6590}` |
| `GET /api/demo` | a catalogação da demo (simulação local) |
| `POST /api/etiquetar` | corpo JSON de entrada → fichas, resumo e glossário aprendido |

## Testes

```bash
make test    # cargo test: núcleo, glossário, aprendizado, máscaras,
             # JSON, gráfico e servidor (health/demo/POST/página)
make check   # testes + grafico byte a byte + demo + exemplo
```

São 12 testes de integração, 100% offline.

## Privacidade

Local e privado por construção: o texto é lido do seu disco ou do
JSON que você colar, a interface escuta só em `127.0.0.1`, segredos
são mascarados antes de qualquer saída e não há nenhum caminho de
rede externa. Sem contas, sem telemetria, sem nuvem. O glossário
aprendido é só uma proposta na saída — o agente não grava nem
renomeia arquivo nenhum.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
