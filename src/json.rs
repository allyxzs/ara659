//! JSON mínimo (só stdlib): parser recursivo completo o bastante para
//! objetos, listas, textos, números, booleanos e null — e escape de
//! saída. Sem crates externas.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(BTreeMap<String, Valor>),
}

impl Valor {
    pub fn texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn lista(&self) -> Option<&[Valor]> {
        match self {
            Valor::Lista(l) => Some(l),
            _ => None,
        }
    }
    pub fn objeto(&self) -> Option<&BTreeMap<String, Valor>> {
        match self {
            Valor::Objeto(o) => Some(o),
            _ => None,
        }
    }
    pub fn campo(&self, nome: &str) -> Option<&Valor> {
        self.objeto().and_then(|o| o.get(nome))
    }
}

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn texto(s: &str) -> String {
    format!("\"{}\"", escapar(s))
}

struct Leitor {
    chars: Vec<char>,
    i: usize,
}

impl Leitor {
    fn pular(&mut self) {
        while self.i < self.chars.len() && self.chars[self.i].is_whitespace() {
            self.i += 1;
        }
    }
    fn espiar(&mut self) -> Result<char, String> {
        self.pular();
        self.chars
            .get(self.i)
            .copied()
            .ok_or_else(|| "fim inesperado do JSON".to_string())
    }
    fn esperar(&mut self, c: char) -> Result<(), String> {
        if self.espiar()? == c {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("esperado '{c}' na posição {}", self.i))
        }
    }
    fn ler_texto(&mut self) -> Result<String, String> {
        self.esperar('"')?;
        let mut s = String::new();
        while self.i < self.chars.len() {
            match self.chars[self.i] {
                '"' => {
                    self.i += 1;
                    return Ok(s);
                }
                '\\' => {
                    self.i += 1;
                    let e = *self
                        .chars
                        .get(self.i)
                        .ok_or("escape incompleto no fim do JSON")?;
                    match e {
                        'n' => s.push('\n'),
                        't' => s.push('\t'),
                        'r' => s.push('\r'),
                        'b' => s.push('\u{0008}'),
                        'f' => s.push('\u{000c}'),
                        'u' => {
                            let hex: String =
                                self.chars.iter().skip(self.i + 1).take(4).collect();
                            if hex.len() < 4 {
                                return Err("escape \\u incompleto".to_string());
                            }
                            let n = u32::from_str_radix(&hex, 16)
                                .map_err(|_| "escape \\u inválido".to_string())?;
                            s.push(char::from_u32(n).unwrap_or('�'));
                            self.i += 4;
                        }
                        outro => s.push(outro),
                    }
                    self.i += 1;
                }
                c => {
                    s.push(c);
                    self.i += 1;
                }
            }
        }
        Err("texto não fechado no JSON".to_string())
    }
    fn ler_valor(&mut self) -> Result<Valor, String> {
        match self.espiar()? {
            '{' => {
                self.i += 1;
                let mut mapa = BTreeMap::new();
                if self.espiar()? == '}' {
                    self.i += 1;
                    return Ok(Valor::Objeto(mapa));
                }
                loop {
                    let chave = self.ler_texto()?;
                    self.esperar(':')?;
                    let valor = self.ler_valor()?;
                    mapa.insert(chave, valor);
                    match self.espiar()? {
                        ',' => self.i += 1,
                        '}' => {
                            self.i += 1;
                            return Ok(Valor::Objeto(mapa));
                        }
                        outro => {
                            return Err(format!(
                                "esperado ',' ou '}}' e veio '{outro}' na posição {}",
                                self.i
                            ))
                        }
                    }
                }
            }
            '[' => {
                self.i += 1;
                let mut lista = Vec::new();
                if self.espiar()? == ']' {
                    self.i += 1;
                    return Ok(Valor::Lista(lista));
                }
                loop {
                    lista.push(self.ler_valor()?);
                    match self.espiar()? {
                        ',' => self.i += 1,
                        ']' => {
                            self.i += 1;
                            return Ok(Valor::Lista(lista));
                        }
                        outro => {
                            return Err(format!(
                                "esperado ',' ou ']' e veio '{outro}' na posição {}",
                                self.i
                            ))
                        }
                    }
                }
            }
            '"' => Ok(Valor::Texto(self.ler_texto()?)),
            _ => {
                let inicio = self.i;
                while self.i < self.chars.len()
                    && !matches!(self.chars[self.i], ',' | '}' | ']' | ' ' | '\n' | '\t' | '\r')
                {
                    self.i += 1;
                }
                let bruto: String = self.chars[inicio..self.i].iter().collect();
                match bruto.as_str() {
                    "true" => Ok(Valor::Bool(true)),
                    "false" => Ok(Valor::Bool(false)),
                    "null" => Ok(Valor::Nulo),
                    _ => bruto
                        .parse::<f64>()
                        .map(Valor::Numero)
                        .map_err(|_| format!("valor inválido no JSON: {bruto}")),
                }
            }
        }
    }
}

/// Analisa um documento JSON completo. Erro descritivo em pt-BR.
pub fn parse(documento: &str) -> Result<Valor, String> {
    let mut leitor = Leitor {
        chars: documento.chars().collect(),
        i: 0,
    };
    let valor = leitor.ler_valor()?;
    leitor.pular();
    if leitor.i < leitor.chars.len() {
        return Err(format!(
            "sobrou conteúdo depois do JSON na posição {}",
            leitor.i
        ));
    }
    Ok(valor)
}
