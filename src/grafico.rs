//! Gráfico SVG determinístico gerado pelo próprio agente a partir
//! da demo: fichas por etiqueta no fichário.

use crate::nucleo;

const CORES: &[&str] = &[
    "#8a5a33", "#2e7d6b", "#b5533c", "#3a6ea5", "#c9932b", "#6b4e8e", "#557755",
    "#a31621",
];

pub fn grafico_svg() -> String {
    let (arquivos, glossario, confirmadas) = nucleo::demo_arquivos();
    let analise = nucleo::analisar(&arquivos, &glossario, &confirmadas);
    let maior = analise
        .por_etiqueta
        .iter()
        .map(|(_, n)| *n)
        .max()
        .unwrap_or(1)
        .max(1);
    let mut barras = String::new();
    let mut y = 104usize;
    for (i, (nome, valor)) in analise.por_etiqueta.iter().enumerate() {
        let largura = 400 * valor / maior;
        let cor = CORES[i % CORES.len()];
        barras.push_str(&format!(
            "<rect x=\"40\" y=\"{y}\" width=\"150\" height=\"30\" rx=\"3\" fill=\"#6e4a26\"/>\n\
             <rect x=\"52\" y=\"{}\" width=\"126\" height=\"16\" rx=\"2\" fill=\"#f4ecd9\"/>\n\
             <text x=\"115\" y=\"{}\" font-size=\"13\" text-anchor=\"middle\" fill=\"#2b2b26\">{nome}</text>\n\
             <rect x=\"210\" y=\"{}\" width=\"{largura}\" height=\"22\" rx=\"3\" fill=\"{cor}\"/>\n\
             <text x=\"{}\" y=\"{}\" font-size=\"15\" fill=\"#2b2b26\">{valor} arquivo(s)</text>\n",
            y + 7,
            y + 20,
            y + 4,
            222 + largura,
            y + 20
        ));
        y += 42;
    }
    let altura = y + 56;
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"{altura}\" \
         viewBox=\"0 0 760 {altura}\" font-family=\"Georgia, serif\">\n\
         <rect width=\"760\" height=\"{altura}\" fill=\"#efe6d4\"/>\n\
         <rect x=\"14\" y=\"14\" width=\"732\" height=\"{}\" rx=\"10\" fill=\"none\" \
         stroke=\"#8a5a33\" stroke-width=\"3\"/>\n\
         <text x=\"40\" y=\"50\" font-size=\"25\" fill=\"#2b2b26\">ARA 659 — Etiquetador Automático</text>\n\
         <text x=\"40\" y=\"78\" font-size=\"15\" fill=\"#6a6558\">demo local: {} arquivos · \
         {} etiquetas propostas · {} sem etiqueta · {} termo(s) aprendido(s) do glossário</text>\n\
         {barras}\
         <text x=\"40\" y=\"{}\" font-size=\"14\" fill=\"#6a6558\">etiqueta pelo conteúdo, \
         não pelo nome · justificativa em cada ficha · 127.0.0.1:6590</text>\n\
         </svg>\n",
        altura - 28,
        analise.fichas.len(),
        analise.total_etiquetas,
        analise.sem_etiqueta,
        analise.termos_aprendidos,
        y + 28
    )
}
