mod chemistry;
mod kinetics;
mod lab;
mod quantities;
mod reaction;
mod water;

use std::{env, fs, path::PathBuf, process::{Command, ExitCode}};

#[derive(Debug, Clone, PartialEq)]
enum TokenKind { Word(String), Text(String), Newline, End }
#[derive(Debug, Clone)]
struct Token { kind: TokenKind, line: usize, column: usize }

fn lex(source: &str) -> Result<Vec<Token>, String> {
    let mut out = Vec::new();
    let mut chars = source.char_indices().peekable();
    let (mut line, mut col) = (1usize, 1usize);
    while let Some((_, ch)) = chars.next() {
        match ch {
            '\n' => { out.push(Token { kind: TokenKind::Newline, line, column: col }); line += 1; col = 1; }
            '\r' if chars.peek().is_some_and(|(_, c)| *c == '\n') => {}
            '\r' => { out.push(Token { kind: TokenKind::Newline, line, column: col }); line += 1; col = 1; }
            ' ' | '\t' => col += 1,
            '#' => { for (_, c) in chars.by_ref() { if c == '\n' { out.push(Token { kind: TokenKind::Newline, line, column: col }); line += 1; col = 1; break; } col += 1; } }
            '"' => {
                let start_line = line; let start_col = col; col += 1;
                let mut value = String::new(); let mut closed = false;
                while let Some((_, c)) = chars.next() {
                    col += 1;
                    match c {
                        '"' => { closed = true; break; }
                        '\n' => return Err(format!("{start_line}:{start_col}: unterminated string")),
                        '\\' => match chars.next() {
                            Some((_, 'n')) => { value.push('\n'); col += 1; }
                            Some((_, 't')) => { value.push('\t'); col += 1; }
                            Some((_, '"')) => { value.push('"'); col += 1; }
                            Some((_, '\\')) => { value.push('\\'); col += 1; }
                            Some((_, other)) => return Err(format!("{line}:{col}: unknown escape \\{other}")),
                            None => return Err(format!("{line}:{col}: incomplete escape")),
                        },
                        other => value.push(other),
                    }
                }
                if !closed { return Err(format!("{start_line}:{start_col}: unterminated string")); }
                out.push(Token { kind: TokenKind::Text(value), line: start_line, column: start_col });
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let start_col = col; let mut word = String::from(c); col += 1;
                while let Some((_, next)) = chars.peek() { if next.is_ascii_alphanumeric() || *next == '_' { word.push(*next); chars.next(); col += 1; } else { break; } }
                out.push(Token { kind: TokenKind::Word(word), line, column: start_col });
            }
            other => return Err(format!("{line}:{col}: unexpected character '{other}'")),
        }
    }
    out.push(Token { kind: TokenKind::End, line, column: col });
    Ok(out)
}

fn parse(tokens: &[Token]) -> Result<Vec<String>, String> {
    let mut i = 0usize;
    fn skip_nl(ts: &[Token], i: &mut usize) { while matches!(ts.get(*i).map(|t| &t.kind), Some(TokenKind::Newline)) { *i += 1; } }
    fn need_word(ts: &[Token], i: &mut usize, expected: &str) -> Result<(), String> {
        let t = &ts[*i];
        if matches!(&t.kind, TokenKind::Word(w) if w == expected) { *i += 1; Ok(()) }
        else { Err(format!("{}:{}: expected keyword '{expected}'", t.line, t.column)) }
    }
    fn line_end(ts: &[Token], i: &mut usize) -> Result<(), String> {
        if matches!(ts.get(*i).map(|t| &t.kind), Some(TokenKind::Newline | TokenKind::End)) { Ok(()) }
        else { let t = &ts[*i]; Err(format!("{}:{}: unexpected text at end of line", t.line, t.column)) }
    }
    skip_nl(tokens, &mut i);
    need_word(tokens, &mut i, "program")?;
    let title = &tokens[i];
    if !matches!(&title.kind, TokenKind::Text(_)) { return Err(format!("{}:{}: expected quoted program title", title.line, title.column)); }
    i += 1; line_end(tokens, &mut i)?; skip_nl(tokens, &mut i);
    need_word(tokens, &mut i, "start")?; line_end(tokens, &mut i)?;
    if matches!(tokens[i].kind, TokenKind::Newline) { i += 1; }
    let mut output = Vec::new();
    loop {
        skip_nl(tokens, &mut i);
        match &tokens[i].kind {
            TokenKind::Word(w) if w == "finish" => { i += 1; line_end(tokens, &mut i)?; break; }
            TokenKind::Word(w) if w == "show" => {
                let t = &tokens[i]; i += 1;
                match &tokens[i].kind { TokenKind::Text(s) => { output.push(s.clone()); i += 1; }, _ => return Err(format!("{}:{}: bootstrap show accepts quoted text only", t.line, t.column)) }
                line_end(tokens, &mut i)?;
            }
            TokenKind::End => return Err(format!("{}:{}: missing 'finish'", tokens[i].line, tokens[i].column)),
            _ => { let t = &tokens[i]; return Err(format!("{}:{}: bootstrap supports only show \"text\" statements", t.line, t.column)); }
        }
        if matches!(tokens[i].kind, TokenKind::Newline) { i += 1; }
    }
    skip_nl(tokens, &mut i);
    if !matches!(tokens[i].kind, TokenKind::End) { let t = &tokens[i]; return Err(format!("{}:{}: unexpected text after 'finish'", t.line, t.column)); }
    Ok(output)
}

fn llvm_ir(lines: &[String]) -> String {
    let mut ir = String::from("; Geber bootstrap LLVM IR\ndefine i32 @main() {\nentry:\n");
    for (n, value) in lines.iter().enumerate() {
        let bytes = value.as_bytes();
        let mut encoded = String::new();
        for b in bytes.iter().copied().chain(std::iter::once(0)) { encoded.push_str(&format!("\\{b:02X}")); }
        ir.push_str(&format!("  %msg{n} = alloca [{len} x i8], align 1\n", len=bytes.len()+1));
        ir.push_str(&format!("  store [{len} x i8] c\"{encoded}\", ptr %msg{n}, align 1\n", len=bytes.len()+1));
        ir.push_str(&format!("  %ptr{n} = getelementptr inbounds [{len} x i8], ptr %msg{n}, i64 0, i64 0\n", len=bytes.len()+1));
        ir.push_str(&format!("  call i32 @puts(ptr %ptr{n})\n"));
    }
    ir.push_str("  ret i32 0\n}\n\ndeclare i32 @puts(ptr)\n");
    ir
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() < 2 || !["check", "run", "build"].contains(&args[0].as_str()) {
        return Err("usage: geber check <file.gbr> | geber run <file.gbr> | geber build <file.gbr> [--emit-llvm]".into());
    }
    let command = &args[0]; let input = PathBuf::from(&args[1]);
    let source = fs::read_to_string(&input).map_err(|e| format!("cannot read {}: {e}", input.display()))?;
    let ast = parse(&lex(&source)?)?;
    if command == "check" { println!("Geber: syntax is valid ({} show statements)", ast.len()); return Ok(()); }
    if command == "run" { for line in ast { println!("{line}"); } return Ok(()); }
    let ir = llvm_ir(&ast);
    let llvm_path = input.with_extension("ll");
    let emit_llvm = args.iter().any(|a| a == "--emit-llvm");
    if emit_llvm { fs::write(&llvm_path, &ir).map_err(|e| format!("cannot write LLVM IR: {e}"))?; }
    let exe_path = input.with_extension("exe");
    let temp_ir = if emit_llvm { llvm_path.clone() } else { input.with_extension("geber.tmp.ll") };
    fs::write(&temp_ir, ir).map_err(|e| format!("cannot write temporary LLVM IR: {e}"))?;
    let result = Command::new("clang").arg(&temp_ir).arg("-o").arg(&exe_path).status()
        .map_err(|_| "clang not found; install LLVM and add its bin directory to PATH".to_string())?;
    if !result.success() { return Err(format!("clang failed with code {}", result.code().map_or_else(|| "signal".into(), |c| c.to_string()))); }
    if temp_ir != llvm_path { let _ = fs::remove_file(temp_ir); }
    println!("Created: {}", exe_path.display());
    Ok(())
}

fn main() -> ExitCode {
    match run() { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("Geber error: {e}"); ExitCode::FAILURE } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn parses_hello_program() {
        let src = "program \"Hello\"\n\nstart\n show \"Hello from Geber!\"\nfinish\n";
        assert_eq!(parse(&lex(src).unwrap()).unwrap(), vec!["Hello from Geber!"]);
    }
    #[test] fn rejects_missing_finish() {
        let src = "program \"x\"\nstart\nshow \"x\"\n";
        assert!(parse(&lex(src).unwrap()).unwrap_err().contains("finish"));
    }
    #[test] fn emits_utf8_string_as_llvm_bytes() {
        let water = "\u{0412}\u{043E}\u{0434}\u{0430}";
        let ir = llvm_ir(&[water.into()]);
        assert!(ir.contains("\\D0\\92\\D0\\BE\\D0\\B4\\D0\\B0\\00"));
    }
}
