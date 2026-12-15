//! ARA 659 — Etiquetador Automático (CLI + servidor local
//! 127.0.0.1:6590). Só biblioteca padrão, zero crates.

use ara659::{grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 659 Etiquetador Automático — arquivos etiquetados pelo conteúdo, não pelo nome.

Uso: ara659 <comando> [opções]

Comandos:
  demo                          demonstração offline (6 arquivos fictícios fixos)
  etiquetar ARQUIVO.json        etiqueta pelo conteúdo (JSON na saída)
  glossario ARQUIVO.json        glossário depois de aprender com as confirmações
  grafico [ARQUIVO]             gera assets/grafico.svg (ou o caminho dado)
  serve [--porta N]             fichário web em 127.0.0.1:6590
  --version / --help

Entrada JSON: {\"arquivos\":[{\"nome\":\"documento1.txt\",\"texto\":\"…\"}],
\"glossario\":{\"minha-etiqueta\":[\"termo\"]},
\"confirmadas\":{\"documento1.txt\":[\"financas\"]}}
Glossário e confirmadas são opcionais. Tudo local e offline:
nenhum texto sai da máquina e segredos são mascarados (••••).
";

fn ler_arquivo(caminho: &str) -> Result<String, String> {
    std::fs::read_to_string(caminho).map_err(|e| format!("não li {caminho}: {e}"))
}

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2)
        .find(|j| j[0] == nome)
        .map(|j| j[1].clone())
}

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n\
         Connection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

/// Lê um pedido HTTP simples: cabeçalho + corpo por Content-Length
/// (teto de 1 MiB). Suficiente para a API local, sem crates.
fn ler_pedido(fluxo: &mut TcpStream) -> Option<(String, String, String)> {
    let mut buf = Vec::new();
    let mut pedaco = [0u8; 8192];
    let fim_cabecalho = loop {
        if let Some(pos) = buf.windows(4).position(|j| j == b"\r\n\r\n") {
            break pos + 4;
        }
        if buf.len() > 64 * 1024 {
            return None;
        }
        match fluxo.read(&mut pedaco) {
            Ok(0) | Err(_) => return None,
            Ok(n) => buf.extend_from_slice(&pedaco[..n]),
        }
    };
    let cabecalho = String::from_utf8_lossy(&buf[..fim_cabecalho]).to_string();
    let mut linhas = cabecalho.lines();
    let mut partes = linhas.next().unwrap_or("").split_whitespace();
    let metodo = partes.next().unwrap_or("").to_string();
    let caminho = partes.next().unwrap_or("").to_string();
    let tamanho: usize = linhas
        .filter_map(|l| l.split_once(':'))
        .find(|(k, _)| k.trim().eq_ignore_ascii_case("content-length"))
        .and_then(|(_, v)| v.trim().parse().ok())
        .unwrap_or(0);
    if tamanho > 1024 * 1024 {
        return Some((metodo, caminho, String::new()));
    }
    let mut corpo = buf[fim_cabecalho..].to_vec();
    while corpo.len() < tamanho {
        match fluxo.read(&mut pedaco) {
            Ok(0) | Err(_) => break,
            Ok(n) => corpo.extend_from_slice(&pedaco[..n]),
        }
    }
    corpo.truncate(tamanho);
    Some((metodo, caminho, String::from_utf8_lossy(&corpo).to_string()))
}

fn atender(mut fluxo: TcpStream) {
    let Some((metodo, caminho, corpo)) = ler_pedido(&mut fluxo) else {
        return;
    };
    let caminho = caminho.split('?').next().unwrap_or("");
    match (metodo.as_str(), caminho) {
        ("GET", "/") => responder(
            &mut fluxo,
            "200 OK",
            "text/html; charset=utf-8",
            web::PAGINA,
        ),
        ("GET", "/api/health") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara659\",\"porta\":6590}",
        ),
        ("GET", "/api/demo") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &nucleo::demo(),
        ),
        ("POST", "/api/etiquetar") => match nucleo::etiquetar_documento(&corpo) {
            Ok(saida) => responder(
                &mut fluxo,
                "200 OK",
                "application/json; charset=utf-8",
                &saida,
            ),
            Err(e) => responder(
                &mut fluxo,
                "400 Bad Request",
                "application/json; charset=utf-8",
                &format!("{{\"erro\":{}}}", json::texto(&e)),
            ),
        },
        _ => responder(
            &mut fluxo,
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada neste fichário\"}",
        ),
    }
}

fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não abri 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 659 Etiquetador Automático em http://127.0.0.1:{porta} (Ctrl+C para fechar o fichário)");
    for fluxo in ouvinte.incoming() {
        if let Ok(fluxo) = fluxo {
            std::thread::spawn(move || atender(fluxo));
        }
    }
    Ok(())
}

fn executar(args: &[String]) -> Result<(), String> {
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto = &args[1.min(args.len())..];
    match comando {
        "--help" | "-h" | "help" => {
            print!("{AJUDA}");
            Ok(())
        }
        "--version" | "version" => {
            println!("ara659 {}", nucleo::VERSAO);
            Ok(())
        }
        "demo" => {
            println!("{}", nucleo::demo());
            Ok(())
        }
        "etiquetar" => {
            let caminho = resto
                .first()
                .ok_or("informe o arquivo JSON (ex.: exemplo/arquivos.json)")?;
            println!("{}", nucleo::etiquetar_documento(&ler_arquivo(caminho)?)?);
            Ok(())
        }
        "glossario" => {
            let caminho = resto
                .first()
                .ok_or("informe o arquivo JSON (ex.: exemplo/arquivos.json)")?;
            println!("{}", nucleo::glossario_documento(&ler_arquivo(caminho)?)?);
            Ok(())
        }
        "grafico" => {
            let destino = resto.first().map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            if let Some(pai) = std::path::Path::new(destino).parent() {
                if !pai.as_os_str().is_empty() {
                    std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(destino, grafico::grafico_svg()).map_err(|e| e.to_string())?;
            println!("gráfico em {destino}");
            Ok(())
        }
        "serve" => {
            let porta: u16 = opcao(resto, "--porta")
                .and_then(|p| p.parse().ok())
                .unwrap_or(6590);
            servir(porta)
        }
        outro => Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::from(1)
        }
    }
}
