# Changelog — ARA 659 Etiquetador Automático

## 1.0.0 — 2026-12-15

- Primeira versão: etiqueta arquivos de texto local pelo conteúdo
  (temas do léxico embutido, glossário do usuário com peso maior e
  palavras-chave repetidas), sempre com justificativa termo a termo
  e confiança explicável (satura em 98%).
- Aprendizado pelo glossário: etiquetas confirmadas pelo usuário
  ensinam termos novos ao glossário sugerido (`glossario` e campo
  `glossario_aprendido`); nada é gravado sem o usuário mandar.
- CLI `demo` / `etiquetar` / `glossario` / `grafico` / `serve`,
  API JSON local (`/api/health`, `/api/demo`, `POST /api/etiquetar`)
  e interface-objeto: fichário catalográfico de biblioteca com
  gavetinhas de madeira, placas de latão e fichas carimbadas.
- Rust só com a biblioteca padrão, zero crates, 127.0.0.1:6590.
