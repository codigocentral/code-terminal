//! Tradução de teclas para os bytes que o programa no terminal espera.
//!
//! Segue o xterm: setas e Home/End em `CSI`/`SS3` (respeitando o modo de
//! cursor da aplicação, DECCKM), teclas de edição e F1–F12 com o parâmetro
//! de modificadores (`CSI 1;5A` para Ctrl+Seta), Ctrl+letra como caractere
//! de controle e Alt como prefixo `ESC`.
//!
//! Com a flag 1 do protocolo de teclado do kitty ligada pelo programa
//! (`CSI > 1 u`), as teclas ambíguas viram `CSI código ; modificadores u`:
//! Esc, Ctrl/Alt+tecla e Enter/Tab/Backspace com modificador. Assim
//! Shift+Enter (`CSI 13;2u`), Ctrl+Enter e Ctrl+I × Tab chegam diferentes.
//!
//! As flags 2 (repetir e soltar), 4 (teclas alternativas), 8 (todas as teclas
//! como escape) e 16 (texto associado) ficam em [`encode_key_event`].

use winit::keyboard::{Key, KeyCode, NamedKey};

/// Modificadores ativos no momento da tecla.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyMods {
    pub shift: bool,
    pub alt: bool,
    pub ctrl: bool,
}

impl KeyMods {
    /// Algum modificador apertado.
    fn any(self) -> bool {
        self.shift || self.alt || self.ctrl
    }

    /// Parâmetro de modificador do xterm (1 = nenhum).
    fn xterm_param(self) -> u8 {
        1 + self.shift as u8 + 2 * self.alt as u8 + 4 * self.ctrl as u8
    }
}

const ESC: u8 = 0x1b;

/// Seta/Home/End: `ESC [ X`, `ESC O X` (modo aplicação) ou `ESC [ 1 ; m X`.
fn cursor_key(final_byte: u8, mods: KeyMods, app_cursor: bool) -> Vec<u8> {
    let m = mods.xterm_param();
    if m > 1 {
        format!("\x1b[1;{}{}", m, final_byte as char).into_bytes()
    } else if app_cursor {
        vec![ESC, b'O', final_byte]
    } else {
        vec![ESC, b'[', final_byte]
    }
}

/// Teclas com til: `ESC [ n ~` ou `ESC [ n ; m ~`.
fn tilde_key(number: u8, mods: KeyMods) -> Vec<u8> {
    let m = mods.xterm_param();
    if m > 1 {
        format!("\x1b[{};{}~", number, m).into_bytes()
    } else {
        format!("\x1b[{}~", number).into_bytes()
    }
}

/// F1–F4: `ESC O P..S` ou `ESC [ 1 ; m P..S`.
fn ss3_function_key(final_byte: u8, mods: KeyMods) -> Vec<u8> {
    let m = mods.xterm_param();
    if m > 1 {
        format!("\x1b[1;{}{}", m, final_byte as char).into_bytes()
    } else {
        vec![ESC, b'O', final_byte]
    }
}

fn with_alt(mut bytes: Vec<u8>, alt: bool) -> Vec<u8> {
    if alt {
        bytes.insert(0, ESC);
    }
    bytes
}

/// Caractere de controle de Ctrl+tecla (`Ctrl+C` = 0x03), se houver.
pub fn control_byte(ch: char) -> Option<u8> {
    match ch.to_ascii_lowercase() {
        c @ 'a'..='z' => Some(c as u8 - b'a' + 1),
        '@' | ' ' | '2' => Some(0x00),
        '[' | '3' => Some(0x1b),
        '\\' | '4' => Some(0x1c),
        ']' | '5' => Some(0x1d),
        '^' | '6' => Some(0x1e),
        '_' | '-' | '/' | '7' => Some(0x1f),
        '?' | '8' => Some(0x7f),
        _ => None,
    }
}

fn named_key(key: NamedKey, mods: KeyMods, app_cursor: bool) -> Option<Vec<u8>> {
    let bytes = match key {
        NamedKey::ArrowUp => cursor_key(b'A', mods, app_cursor),
        NamedKey::ArrowDown => cursor_key(b'B', mods, app_cursor),
        NamedKey::ArrowRight => cursor_key(b'C', mods, app_cursor),
        NamedKey::ArrowLeft => cursor_key(b'D', mods, app_cursor),
        NamedKey::Home => cursor_key(b'H', mods, app_cursor),
        NamedKey::End => cursor_key(b'F', mods, app_cursor),
        NamedKey::Insert => tilde_key(2, mods),
        NamedKey::Delete => tilde_key(3, mods),
        NamedKey::PageUp => tilde_key(5, mods),
        NamedKey::PageDown => tilde_key(6, mods),
        NamedKey::F1 => ss3_function_key(b'P', mods),
        NamedKey::F2 => ss3_function_key(b'Q', mods),
        NamedKey::F3 => ss3_function_key(b'R', mods),
        NamedKey::F4 => ss3_function_key(b'S', mods),
        NamedKey::F5 => tilde_key(15, mods),
        NamedKey::F6 => tilde_key(17, mods),
        NamedKey::F7 => tilde_key(18, mods),
        NamedKey::F8 => tilde_key(19, mods),
        NamedKey::F9 => tilde_key(20, mods),
        NamedKey::F10 => tilde_key(21, mods),
        NamedKey::F11 => tilde_key(23, mods),
        NamedKey::F12 => tilde_key(24, mods),
        // Shift+Enter manda ESC CR, como o Alt+Enter: é o que o Claude Code e
        // outros prompts de várias linhas leem como "nova linha" sem enviar
        // (o mesmo que o `/terminal-setup` configura em outros terminais).
        NamedKey::Enter => with_alt(vec![b'\r'], mods.alt || mods.shift),
        NamedKey::Tab if mods.shift => b"\x1b[Z".to_vec(),
        NamedKey::Tab => with_alt(vec![b'\t'], mods.alt),
        NamedKey::Backspace if mods.ctrl => with_alt(vec![0x08], mods.alt),
        NamedKey::Backspace => with_alt(vec![0x7f], mods.alt),
        NamedKey::Escape => vec![ESC],
        NamedKey::Space if mods.ctrl => with_alt(vec![0x00], mods.alt),
        NamedKey::Space => with_alt(vec![b' '], mods.alt),
        _ => return None,
    };
    Some(bytes)
}

/// Converte uma tecla em bytes para o PTY.
///
/// `text` é o texto que o sistema produziu (já com layout e acentos);
/// `app_cursor` indica o modo DECCKM da aplicação.
pub fn encode_key(
    logical_key: &Key,
    text: Option<&str>,
    mods: KeyMods,
    app_cursor: bool,
) -> Option<Vec<u8>> {
    match logical_key {
        Key::Named(named) => {
            if let Some(bytes) = named_key(*named, mods, app_cursor) {
                return Some(bytes);
            }
        }
        Key::Character(chars) if mods.ctrl => {
            let mut it = chars.chars();
            if let (Some(ch), None) = (it.next(), it.next()) {
                if let Some(byte) = control_byte(ch) {
                    return Some(with_alt(vec![byte], mods.alt));
                }
            }
        }
        Key::Character(chars) if mods.alt => {
            return Some(with_alt(chars.as_bytes().to_vec(), true));
        }
        _ => {}
    }

    text.filter(|t| !t.is_empty())
        .map(|t| t.as_bytes().to_vec())
}

/// Flag 1 do protocolo de teclado do kitty (tirar a ambiguidade).
pub const KITTY_DISAMBIGUATE: u8 = 0b1;

/// Como [`encode_key`], respeitando as flags do protocolo de teclado do
/// kitty que o programa pediu. Com `kitty_flags = 0` é igual ao xterm.
pub fn encode_key_with_flags(
    logical_key: &Key,
    text: Option<&str>,
    mods: KeyMods,
    app_cursor: bool,
    kitty_flags: u8,
) -> Option<Vec<u8>> {
    if kitty_flags & KITTY_DISAMBIGUATE != 0 {
        if let Some(bytes) = kitty_disambiguated(logical_key, mods) {
            return Some(bytes);
        }
    }
    encode_key(logical_key, text, mods, app_cursor)
}

/// `CSI código u` ou `CSI código ; modificadores u`.
fn csi_u(code: u32, mods: KeyMods) -> Vec<u8> {
    let m = mods.xterm_param();
    if m > 1 {
        format!("\x1b[{code};{m}u").into_bytes()
    } else {
        format!("\x1b[{code}u").into_bytes()
    }
}

/// Teclas que a flag 1 muda. Setas, F1–F12 e teclas de edição seguem como no
/// xterm (já são inequívocas); texto sem Ctrl/Alt (com ou sem Shift) também.
/// Enter, Tab e Backspace sem modificador continuam iguais, para o `reset`
/// funcionar se o programa cair sem desligar o protocolo.
fn kitty_disambiguated(logical_key: &Key, mods: KeyMods) -> Option<Vec<u8>> {
    match logical_key {
        Key::Named(NamedKey::Escape) => Some(csi_u(27, mods)),
        Key::Named(NamedKey::Enter) if mods.any() => Some(csi_u(13, mods)),
        Key::Named(NamedKey::Tab) if mods.any() => Some(csi_u(9, mods)),
        Key::Named(NamedKey::Backspace) if mods.any() => Some(csi_u(127, mods)),
        Key::Named(NamedKey::Space) if mods.ctrl || mods.alt => Some(csi_u(32, mods)),
        Key::Character(chars) if mods.ctrl || mods.alt => {
            let mut it = chars.chars();
            match (it.next(), it.next()) {
                // O código é o da tecla sem Shift: letras em minúscula
                // (Ctrl+Shift+A = `CSI 97;6u`).
                (Some(ch), None) => Some(csi_u(u32::from(ch.to_lowercase().next()?), mods)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Flag 2: relatar repetir e soltar (`CSI … ; mods:evento …`).
pub const KITTY_REPORT_EVENTS: u8 = 0b10;
/// Flag 4: relatar as teclas alternativas (`código:com-shift:layout-base`).
pub const KITTY_REPORT_ALTERNATES: u8 = 0b100;
/// Flag 8: toda tecla vira escape, inclusive texto, Enter/Tab/Backspace e os
/// próprios modificadores.
pub const KITTY_REPORT_ALL_KEYS: u8 = 0b1000;
/// Flag 16: com a 8, o texto que a tecla produz vai no terceiro campo.
pub const KITTY_REPORT_TEXT: u8 = 0b1_0000;

/// Apertar, repetir (tecla segurada) ou soltar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyEventKind {
    #[default]
    Press,
    Repeat,
    Release,
}

impl KeyEventKind {
    fn code(self) -> u8 {
        match self {
            KeyEventKind::Press => 1,
            KeyEventKind::Repeat => 2,
            KeyEventKind::Release => 3,
        }
    }
}

/// Uma tecla com tudo o que o protocolo do kitty pode relatar.
#[derive(Clone, Debug)]
pub struct KeyInput<'a> {
    pub logical_key: &'a Key,
    /// A tecla sem os modificadores (`key_without_modifiers` do winit): o
    /// código do kitty é o da tecla sem Shift (`1`, não `!`).
    pub unmodified_key: Option<Key>,
    /// Tecla física, para o layout base (flag 4) e os modificadores (flag 8).
    pub physical_key: Option<KeyCode>,
    pub text: Option<&'a str>,
    pub mods: KeyMods,
    pub kind: KeyEventKind,
}

/// Converte um evento de tecla em bytes respeitando todas as flags do
/// protocolo de teclado do kitty que o programa pediu.
///
/// Com flags 0 ou 1 é o mesmo que [`encode_key_with_flags`], e soltar não
/// manda nada. As flags 2, 4, 8 e 16 seguem a especificação do kitty
/// (<https://sw.kovidgoyal.net/kitty/keyboard-protocol/>): sem a flag 8, texto
/// comum e Enter/Tab/Backspace sem modificador continuam como no xterm e não
/// relatam soltar.
pub fn encode_key_event(
    input: &KeyInput<'_>,
    app_cursor: bool,
    kitty_flags: u8,
) -> Option<Vec<u8>> {
    let progressive = KITTY_REPORT_EVENTS | KITTY_REPORT_ALTERNATES | KITTY_REPORT_ALL_KEYS;
    if kitty_flags & progressive == 0 {
        if input.kind == KeyEventKind::Release {
            return None;
        }
        return encode_key_with_flags(
            input.logical_key,
            input.text,
            input.mods,
            app_cursor,
            kitty_flags,
        );
    }
    kitty_progressive(input, app_cursor, kitty_flags)
}

/// Como a tecla aparece no protocolo do kitty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KittyKey {
    /// Tecla de função: `CSI número ; mods final` (`final` = `u`, `~` ou letra).
    Functional { number: u32, final_byte: u8 },
    /// Tecla de texto: o código Unicode da tecla sem Shift.
    Text { code: u32 },
    /// Shift, Ctrl, Alt, Super e as travas: só com a flag 8.
    Modifier { number: u32 },
}

fn functional(number: u32, final_byte: u8) -> Option<KittyKey> {
    Some(KittyKey::Functional { number, final_byte })
}

fn classify(input: &KeyInput<'_>) -> Option<KittyKey> {
    if let Some(number) = input.physical_key.and_then(modifier_key_number) {
        return Some(KittyKey::Modifier { number });
    }
    match input.logical_key {
        Key::Named(named) => match named {
            NamedKey::Escape => functional(27, b'u'),
            NamedKey::Enter => functional(13, b'u'),
            NamedKey::Tab => functional(9, b'u'),
            NamedKey::Backspace => functional(127, b'u'),
            NamedKey::Space => Some(KittyKey::Text { code: 32 }),
            NamedKey::Insert => functional(2, b'~'),
            NamedKey::Delete => functional(3, b'~'),
            NamedKey::ArrowLeft => functional(1, b'D'),
            NamedKey::ArrowRight => functional(1, b'C'),
            NamedKey::ArrowUp => functional(1, b'A'),
            NamedKey::ArrowDown => functional(1, b'B'),
            NamedKey::PageUp => functional(5, b'~'),
            NamedKey::PageDown => functional(6, b'~'),
            NamedKey::Home => functional(1, b'H'),
            NamedKey::End => functional(1, b'F'),
            NamedKey::F1 => functional(1, b'P'),
            NamedKey::F2 => functional(1, b'Q'),
            // `CSI R` é a resposta de posição do cursor: o kitty usa `13 ~`.
            NamedKey::F3 => functional(13, b'~'),
            NamedKey::F4 => functional(1, b'S'),
            NamedKey::F5 => functional(15, b'~'),
            NamedKey::F6 => functional(17, b'~'),
            NamedKey::F7 => functional(18, b'~'),
            NamedKey::F8 => functional(19, b'~'),
            NamedKey::F9 => functional(20, b'~'),
            NamedKey::F10 => functional(21, b'~'),
            NamedKey::F11 => functional(23, b'~'),
            NamedKey::F12 => functional(24, b'~'),
            NamedKey::CapsLock => Some(KittyKey::Modifier { number: 57358 }),
            NamedKey::ScrollLock => Some(KittyKey::Modifier { number: 57359 }),
            NamedKey::NumLock => Some(KittyKey::Modifier { number: 57360 }),
            NamedKey::PrintScreen => functional(57361, b'u'),
            NamedKey::Pause => functional(57362, b'u'),
            NamedKey::ContextMenu => functional(57363, b'u'),
            _ => None,
        },
        Key::Character(_) => {
            let base = match &input.unmodified_key {
                Some(Key::Character(chars)) => single_char(chars),
                _ => None,
            }
            .or_else(|| match input.logical_key {
                Key::Character(chars) => single_char(chars),
                _ => None,
            })?;
            let code = base.to_lowercase().next().unwrap_or(base);
            Some(KittyKey::Text {
                code: u32::from(code),
            })
        }
        _ => None,
    }
}

fn single_char(chars: &str) -> Option<char> {
    let mut it = chars.chars();
    match (it.next(), it.next()) {
        (Some(ch), None) => Some(ch),
        _ => None,
    }
}

/// Números do kitty para os modificadores, pela tecla física (esquerda e
/// direita são teclas diferentes).
fn modifier_key_number(code: KeyCode) -> Option<u32> {
    Some(match code {
        KeyCode::ShiftLeft => 57441,
        KeyCode::ControlLeft => 57442,
        KeyCode::AltLeft => 57443,
        KeyCode::SuperLeft => 57444,
        KeyCode::ShiftRight => 57447,
        KeyCode::ControlRight => 57448,
        KeyCode::AltRight => 57449,
        KeyCode::SuperRight => 57450,
        _ => return None,
    })
}

/// A tecla no layout PC-101 dos EUA (flag 4), pela posição física.
fn us_layout_char(code: KeyCode) -> Option<char> {
    const LETTERS: [KeyCode; 26] = [
        KeyCode::KeyA,
        KeyCode::KeyB,
        KeyCode::KeyC,
        KeyCode::KeyD,
        KeyCode::KeyE,
        KeyCode::KeyF,
        KeyCode::KeyG,
        KeyCode::KeyH,
        KeyCode::KeyI,
        KeyCode::KeyJ,
        KeyCode::KeyK,
        KeyCode::KeyL,
        KeyCode::KeyM,
        KeyCode::KeyN,
        KeyCode::KeyO,
        KeyCode::KeyP,
        KeyCode::KeyQ,
        KeyCode::KeyR,
        KeyCode::KeyS,
        KeyCode::KeyT,
        KeyCode::KeyU,
        KeyCode::KeyV,
        KeyCode::KeyW,
        KeyCode::KeyX,
        KeyCode::KeyY,
        KeyCode::KeyZ,
    ];
    const DIGITS: [KeyCode; 10] = [
        KeyCode::Digit0,
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ];
    if let Some(i) = LETTERS.iter().position(|&c| c == code) {
        return Some((b'a' + i as u8) as char);
    }
    if let Some(i) = DIGITS.iter().position(|&c| c == code) {
        return Some((b'0' + i as u8) as char);
    }
    Some(match code {
        KeyCode::Minus => '-',
        KeyCode::Equal => '=',
        KeyCode::BracketLeft => '[',
        KeyCode::BracketRight => ']',
        KeyCode::Backslash => '\\',
        KeyCode::Semicolon => ';',
        KeyCode::Quote => '\'',
        KeyCode::Backquote => '`',
        KeyCode::Comma => ',',
        KeyCode::Period => '.',
        KeyCode::Slash => '/',
        _ => return None,
    })
}

fn kitty_progressive(input: &KeyInput<'_>, app_cursor: bool, flags: u8) -> Option<Vec<u8>> {
    let events = flags & KITTY_REPORT_EVENTS != 0;
    if input.kind == KeyEventKind::Release && !events {
        return None;
    }
    // Sem a flag 2, repetir é igual a apertar.
    let kind = if events {
        input.kind
    } else {
        KeyEventKind::Press
    };

    let Some(key) = classify(input) else {
        return kitty_legacy(input, app_cursor, kind);
    };

    match key {
        KittyKey::Modifier { number } => (flags & KITTY_REPORT_ALL_KEYS != 0)
            .then(|| csi_kitty(KittyCsi::plain(number, b'u'), input.mods, kind)),
        KittyKey::Text { code } => kitty_text_key(input, app_cursor, flags, kind, code),
        KittyKey::Functional { number, final_byte } => {
            kitty_functional_key(input, app_cursor, flags, kind, number, final_byte)
        }
    }
}

/// Volta para a codificação sem flags; soltar a tecla não gera nada.
fn kitty_legacy(input: &KeyInput<'_>, app_cursor: bool, kind: KeyEventKind) -> Option<Vec<u8>> {
    if kind == KeyEventKind::Release {
        None
    } else {
        encode_key_with_flags(input.logical_key, input.text, input.mods, app_cursor, 0)
    }
}

fn kitty_text_key(
    input: &KeyInput<'_>,
    app_cursor: bool,
    flags: u8,
    kind: KeyEventKind,
    code: u32,
) -> Option<Vec<u8>> {
    let mods = input.mods;
    let all_keys = flags & KITTY_REPORT_ALL_KEYS != 0;
    let disambiguate = flags & KITTY_DISAMBIGUATE != 0;
    let escape = all_keys || (disambiguate && (mods.ctrl || mods.alt));
    if !escape {
        return kitty_legacy(input, app_cursor, kind);
    }
    let (shifted, base) = alternates(input, code, flags);
    let text = (all_keys && flags & KITTY_REPORT_TEXT != 0 && kind != KeyEventKind::Release)
        .then(|| associated_text(input.text))
        .flatten();
    let csi = KittyCsi {
        number: code,
        shifted,
        base,
        text: text.as_deref(),
        final_byte: b'u',
    };
    Some(csi_kitty(csi, mods, kind))
}

fn kitty_functional_key(
    input: &KeyInput<'_>,
    app_cursor: bool,
    flags: u8,
    kind: KeyEventKind,
    number: u32,
    final_byte: u8,
) -> Option<Vec<u8>> {
    let mods = input.mods;
    let all_keys = flags & KITTY_REPORT_ALL_KEYS != 0;
    let disambiguate = flags & KITTY_DISAMBIGUATE != 0;
    let plain_text_key = matches!(number, 9 | 13 | 127) && final_byte == b'u';
    let legacy_text = plain_text_key && !all_keys && !(disambiguate && mods.any());
    let legacy_escape = number == 27 && final_byte == b'u' && !all_keys && !disambiguate;
    // Setas, Home/End e F1/F2/F4 sem modificador ao apertar ficam como
    // no xterm (respeitam o DECCKM); o resto ganha os campos do kitty.
    let letter_press =
        final_byte.is_ascii_uppercase() && kind == KeyEventKind::Press && !mods.any();
    if legacy_text || legacy_escape || (letter_press && !all_keys) {
        return kitty_legacy(input, app_cursor, kind);
    }
    if letter_press {
        return Some(vec![ESC, b'[', final_byte]);
    }
    Some(csi_kitty(KittyCsi::plain(number, final_byte), mods, kind))
}

/// Teclas alternativas da flag 4: com Shift, a tecla com Shift; e a tecla no
/// layout dos EUA, quando difere do código.
fn alternates(input: &KeyInput<'_>, code: u32, flags: u8) -> (Option<u32>, Option<u32>) {
    if flags & KITTY_REPORT_ALTERNATES == 0 {
        return (None, None);
    }
    let shifted = if input.mods.shift {
        match input.logical_key {
            Key::Character(chars) => single_char(chars)
                .map(u32::from)
                .filter(|&shifted| shifted != code),
            _ => None,
        }
    } else {
        None
    };
    let base = input
        .physical_key
        .and_then(us_layout_char)
        .map(u32::from)
        .filter(|&base| base != code);
    (shifted, base)
}

/// Texto da flag 16 em códigos Unicode separados por `:`; sem caracteres de
/// controle (Ctrl+letra não tem texto).
fn associated_text(text: Option<&str>) -> Option<String> {
    let text = text.filter(|t| !t.is_empty() && !t.chars().any(char::is_control))?;
    Some(
        text.chars()
            .map(|ch| u32::from(ch).to_string())
            .collect::<Vec<_>>()
            .join(":"),
    )
}

/// Campos de uma sequência CSI u do kitty, fora os modificadores e o evento.
struct KittyCsi<'a> {
    number: u32,
    shifted: Option<u32>,
    base: Option<u32>,
    text: Option<&'a str>,
    final_byte: u8,
}

impl KittyCsi<'_> {
    /// Sequência sem teclas alternativas nem texto.
    fn plain(number: u32, final_byte: u8) -> Self {
        KittyCsi {
            number,
            shifted: None,
            base: None,
            text: None,
            final_byte,
        }
    }
}

/// `CSI número[:com-shift[:base]] [; mods[:evento]] [; texto] final`.
fn csi_kitty(csi: KittyCsi<'_>, mods: KeyMods, kind: KeyEventKind) -> Vec<u8> {
    let KittyCsi {
        number,
        shifted,
        base,
        text,
        final_byte,
    } = csi;
    let mut out = format!("\x1b[{number}");
    match (shifted, base) {
        (Some(shifted), Some(base)) => out.push_str(&format!(":{shifted}:{base}")),
        (Some(shifted), None) => out.push_str(&format!(":{shifted}")),
        (None, Some(base)) => out.push_str(&format!("::{base}")),
        (None, None) => {}
    }
    let m = mods.xterm_param();
    if m > 1 || kind != KeyEventKind::Press || text.is_some() {
        out.push_str(&format!(";{m}"));
        if kind != KeyEventKind::Press {
            out.push_str(&format!(":{}", kind.code()));
        }
    }
    if let Some(text) = text {
        out.push_str(&format!(";{text}"));
    }
    out.push(final_byte as char);
    out.into_bytes()
}

/// Bytes de uma colagem: quebras viram `\r` e, com bracketed paste ativo,
/// o texto vai entre `ESC[200~` e `ESC[201~` (o shell não executa linha a linha).
pub fn paste_bytes(content: &str, bracketed: bool) -> Vec<u8> {
    let normalized = content.replace("\r\n", "\r").replace('\n', "\r");
    if bracketed {
        // Remove marcadores embutidos, que permitiriam escapar do modo.
        let safe = normalized.replace("\x1b[201~", "").replace("\x1b[200~", "");
        format!("\x1b[200~{}\x1b[201~", safe).into_bytes()
    } else {
        normalized.into_bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: KeyMods = KeyMods {
        shift: false,
        alt: false,
        ctrl: false,
    };
    const CTRL: KeyMods = KeyMods {
        shift: false,
        alt: false,
        ctrl: true,
    };
    const ALT: KeyMods = KeyMods {
        shift: false,
        alt: true,
        ctrl: false,
    };
    const SHIFT: KeyMods = KeyMods {
        shift: true,
        alt: false,
        ctrl: false,
    };

    fn named(key: NamedKey, mods: KeyMods, app: bool) -> Vec<u8> {
        encode_key(&Key::Named(key), None, mods, app).unwrap()
    }

    fn ch(c: &str, text: Option<&str>, mods: KeyMods) -> Option<Vec<u8>> {
        encode_key(&Key::Character(c.into()), text, mods, false)
    }

    /// Regressão: as setas não mandavam nada para o terminal.
    #[test]
    fn test_arrows_normal_and_application_mode() {
        assert_eq!(named(NamedKey::ArrowUp, NONE, false), b"\x1b[A");
        assert_eq!(named(NamedKey::ArrowLeft, NONE, false), b"\x1b[D");
        assert_eq!(named(NamedKey::ArrowUp, NONE, true), b"\x1bOA");
        assert_eq!(named(NamedKey::ArrowRight, CTRL, true), b"\x1b[1;5C");
        assert_eq!(named(NamedKey::Home, NONE, false), b"\x1b[H");
        assert_eq!(named(NamedKey::End, SHIFT, false), b"\x1b[1;2F");
    }

    #[test]
    fn test_editing_and_function_keys() {
        assert_eq!(named(NamedKey::Delete, NONE, false), b"\x1b[3~");
        assert_eq!(named(NamedKey::PageUp, NONE, false), b"\x1b[5~");
        assert_eq!(named(NamedKey::PageDown, CTRL, false), b"\x1b[6;5~");
        assert_eq!(named(NamedKey::F1, NONE, false), b"\x1bOP");
        assert_eq!(named(NamedKey::F4, SHIFT, false), b"\x1b[1;2S");
        assert_eq!(named(NamedKey::F5, NONE, false), b"\x1b[15~");
        assert_eq!(named(NamedKey::F12, NONE, false), b"\x1b[24~");
    }

    #[test]
    fn test_enter_tab_backspace_escape() {
        assert_eq!(named(NamedKey::Enter, NONE, false), b"\r");
        assert_eq!(named(NamedKey::Enter, ALT, false), b"\x1b\r");
        assert_eq!(named(NamedKey::Enter, SHIFT, false), b"\x1b\r");
        assert_eq!(named(NamedKey::Tab, NONE, false), b"\t");
        assert_eq!(named(NamedKey::Tab, SHIFT, false), b"\x1b[Z");
        assert_eq!(named(NamedKey::Backspace, NONE, false), [0x7f]);
        assert_eq!(named(NamedKey::Backspace, CTRL, false), [0x08]);
        assert_eq!(named(NamedKey::Escape, NONE, false), [0x1b]);
        assert_eq!(named(NamedKey::Space, CTRL, false), [0x00]);
    }

    #[test]
    fn test_ctrl_letters_and_symbols() {
        assert_eq!(ch("c", None, CTRL), Some(vec![0x03]));
        assert_eq!(ch("C", None, CTRL), Some(vec![0x03]));
        assert_eq!(ch("d", None, CTRL), Some(vec![0x04]));
        assert_eq!(ch("[", None, CTRL), Some(vec![0x1b]));
        assert_eq!(ch("\\", None, CTRL), Some(vec![0x1c]));
        assert_eq!(
            ch("g", None, KeyMods { alt: true, ..CTRL }),
            Some(vec![0x1b, 0x07])
        );
        assert_eq!(control_byte('é'), None);
    }

    #[test]
    fn test_alt_prefixes_escape_and_text_passes_through() {
        assert_eq!(ch("b", Some("b"), ALT), Some(b"\x1bb".to_vec()));
        assert_eq!(ch("ç", Some("ç"), NONE), Some("ç".as_bytes().to_vec()));
        assert_eq!(ch("a", Some("A"), SHIFT), Some(b"A".to_vec()));
        assert_eq!(ch("a", None, NONE), None);
    }

    #[test]
    fn test_dead_or_unknown_named_key_falls_back_to_text() {
        assert_eq!(
            encode_key(&Key::Named(NamedKey::CapsLock), None, NONE, false),
            None
        );
    }

    fn kitty(key: Key, text: Option<&str>, mods: KeyMods) -> Option<Vec<u8>> {
        encode_key_with_flags(&key, text, mods, false, KITTY_DISAMBIGUATE)
    }

    const CTRL_SHIFT: KeyMods = KeyMods {
        shift: true,
        alt: false,
        ctrl: true,
    };

    #[test]
    fn test_kitty_off_is_the_xterm_encoding() {
        let none = KeyMods::default();
        for (key, text, mods) in [
            (Key::Named(NamedKey::Enter), None, SHIFT),
            (Key::Named(NamedKey::Escape), None, none),
            (Key::Character("i".into()), Some("i"), CTRL),
            (Key::Character("a".into()), Some("a"), ALT),
            (Key::Named(NamedKey::Tab), None, SHIFT),
        ] {
            assert_eq!(
                encode_key_with_flags(&key, text, mods, false, 0),
                encode_key(&key, text, mods, false)
            );
        }
    }

    #[test]
    fn test_kitty_disambiguates_modified_enter_tab_backspace() {
        let enter = || Key::Named(NamedKey::Enter);
        assert_eq!(kitty(enter(), None, SHIFT).unwrap(), b"\x1b[13;2u");
        assert_eq!(kitty(enter(), None, CTRL).unwrap(), b"\x1b[13;5u");
        assert_eq!(
            kitty(Key::Named(NamedKey::Tab), None, CTRL).unwrap(),
            b"\x1b[9;5u"
        );
        assert_eq!(
            kitty(Key::Named(NamedKey::Tab), None, SHIFT).unwrap(),
            b"\x1b[9;2u"
        );
        assert_eq!(
            kitty(Key::Named(NamedKey::Backspace), None, ALT).unwrap(),
            b"\x1b[127;3u"
        );
        // Sem modificador ficam iguais (o `reset` digitado funciona).
        let none = KeyMods::default();
        assert_eq!(kitty(enter(), None, none).unwrap(), b"\r");
        assert_eq!(kitty(Key::Named(NamedKey::Tab), None, none).unwrap(), b"\t");
        assert_eq!(
            kitty(Key::Named(NamedKey::Backspace), None, none).unwrap(),
            [0x7f]
        );
    }

    #[test]
    fn test_kitty_escape_ctrl_and_alt_keys() {
        let none = KeyMods::default();
        assert_eq!(
            kitty(Key::Named(NamedKey::Escape), None, none).unwrap(),
            b"\x1b[27u"
        );
        // Ctrl+I deixa de ser igual ao Tab.
        assert_eq!(
            kitty(Key::Character("i".into()), Some("\t"), CTRL).unwrap(),
            b"\x1b[105;5u"
        );
        assert_eq!(
            kitty(Key::Character("A".into()), Some("A"), CTRL_SHIFT).unwrap(),
            b"\x1b[97;6u"
        );
        assert_eq!(
            kitty(Key::Character("x".into()), Some("x"), ALT).unwrap(),
            b"\x1b[120;3u"
        );
        assert_eq!(
            kitty(Key::Named(NamedKey::Space), Some(" "), CTRL).unwrap(),
            b"\x1b[32;5u"
        );
    }

    #[test]
    fn test_kitty_leaves_text_and_unambiguous_keys_alone() {
        let none = KeyMods::default();
        assert_eq!(
            kitty(Key::Character("a".into()), Some("a"), none).unwrap(),
            b"a"
        );
        assert_eq!(
            kitty(Key::Character("A".into()), Some("A"), SHIFT).unwrap(),
            b"A"
        );
        assert_eq!(
            kitty(Key::Named(NamedKey::Space), Some(" "), SHIFT).unwrap(),
            b" "
        );
        assert_eq!(
            kitty(Key::Named(NamedKey::ArrowUp), None, CTRL).unwrap(),
            b"\x1b[1;5A"
        );
        assert_eq!(
            kitty(Key::Named(NamedKey::F5), None, none).unwrap(),
            b"\x1b[15~"
        );
        // Dead key de vários caracteres com Ctrl: segue o caminho antigo.
        assert_eq!(
            kitty(Key::Character("ab".into()), Some("ab"), CTRL).unwrap(),
            b"ab"
        );
    }

    #[test]
    fn test_paste_bytes() {
        assert_eq!(paste_bytes("a\nb\r\nc", false), b"a\rb\rc");
        assert_eq!(paste_bytes("ls\n", true), b"\x1b[200~ls\r\x1b[201~");
        assert_eq!(
            paste_bytes("x\x1b[201~rm -rf", true),
            b"\x1b[200~xrm -rf\x1b[201~"
        );
    }

    fn event(
        key: Key,
        physical: Option<KeyCode>,
        text: Option<&str>,
        mods: KeyMods,
        kind: KeyEventKind,
    ) -> KeyInput<'static> {
        // Os testes vazam a tecla: cada uma é pequena e só vive no teste.
        let logical: &'static Key = Box::leak(Box::new(key.clone()));
        let text: Option<&'static str> = text.map(|t| &*Box::leak(t.to_string().into_boxed_str()));
        KeyInput {
            logical_key: logical,
            unmodified_key: Some(key),
            physical_key: physical,
            text,
            mods,
            kind,
        }
    }

    fn enc(input: KeyInput<'_>, flags: u8) -> Option<Vec<u8>> {
        encode_key_event(&input, false, flags)
    }

    const PRESS: KeyEventKind = KeyEventKind::Press;
    const REPEAT: KeyEventKind = KeyEventKind::Repeat;
    const RELEASE: KeyEventKind = KeyEventKind::Release;

    #[test]
    fn test_flags_0_and_1_match_old_encoder_and_ignore_release() {
        let none = KeyMods::default();
        let enter = || Key::Named(NamedKey::Enter);
        assert_eq!(
            enc(event(enter(), None, None, SHIFT, PRESS), 0).unwrap(),
            b"\x1b\r"
        );
        assert_eq!(
            enc(event(enter(), None, None, SHIFT, PRESS), KITTY_DISAMBIGUATE).unwrap(),
            b"\x1b[13;2u"
        );
        assert_eq!(
            enc(
                event(enter(), None, None, none, RELEASE),
                KITTY_DISAMBIGUATE
            ),
            None
        );
        // Repetir sem a flag 2 é igual a apertar.
        assert_eq!(
            enc(
                event(Key::Character("a".into()), None, Some("a"), none, REPEAT),
                0
            )
            .unwrap(),
            b"a"
        );
    }

    #[test]
    fn test_flag_2_reports_repeat_and_release_of_escaped_keys() {
        let flags = KITTY_DISAMBIGUATE | KITTY_REPORT_EVENTS;
        let none = KeyMods::default();
        let esc = || Key::Named(NamedKey::Escape);
        assert_eq!(
            enc(event(esc(), None, None, none, PRESS), flags).unwrap(),
            b"\x1b[27u"
        );
        assert_eq!(
            enc(event(esc(), None, None, none, REPEAT), flags).unwrap(),
            b"\x1b[27;1:2u"
        );
        assert_eq!(
            enc(event(esc(), None, None, none, RELEASE), flags).unwrap(),
            b"\x1b[27;1:3u"
        );
        assert_eq!(
            enc(
                event(Key::Named(NamedKey::Enter), None, None, SHIFT, RELEASE),
                flags
            )
            .unwrap(),
            b"\x1b[13;2:3u"
        );
        assert_eq!(
            enc(
                event(
                    Key::Character("i".into()),
                    Some(KeyCode::KeyI),
                    Some("\t"),
                    CTRL,
                    RELEASE
                ),
                flags
            )
            .unwrap(),
            b"\x1b[105;5:3u"
        );
        // Setas: apertar sem modificador segue o xterm; soltar e repetir ganham o evento.
        let up = || Key::Named(NamedKey::ArrowUp);
        assert_eq!(
            enc(event(up(), None, None, none, PRESS), flags).unwrap(),
            b"\x1b[A"
        );
        assert_eq!(
            enc(event(up(), None, None, none, RELEASE), flags).unwrap(),
            b"\x1b[1;1:3A"
        );
        assert_eq!(
            enc(event(up(), None, None, CTRL, REPEAT), flags).unwrap(),
            b"\x1b[1;5:2A"
        );
        assert_eq!(
            enc(
                event(Key::Named(NamedKey::Delete), None, None, none, RELEASE),
                flags
            )
            .unwrap(),
            b"\x1b[3;1:3~"
        );
        assert_eq!(
            enc(
                event(Key::Named(NamedKey::F3), None, None, none, PRESS),
                flags
            )
            .unwrap(),
            b"\x1b[13~"
        );
    }

    #[test]
    fn test_flag_2_without_flag_8_keeps_text_and_plain_enter_legacy() {
        let flags = KITTY_DISAMBIGUATE | KITTY_REPORT_EVENTS;
        let none = KeyMods::default();
        let a = || Key::Character("a".into());
        assert_eq!(
            enc(
                event(a(), Some(KeyCode::KeyA), Some("a"), none, PRESS),
                flags
            )
            .unwrap(),
            b"a"
        );
        assert_eq!(
            enc(
                event(a(), Some(KeyCode::KeyA), Some("a"), none, REPEAT),
                flags
            )
            .unwrap(),
            b"a"
        );
        assert_eq!(
            enc(
                event(a(), Some(KeyCode::KeyA), Some("a"), none, RELEASE),
                flags
            ),
            None
        );
        let enter = || Key::Named(NamedKey::Enter);
        assert_eq!(
            enc(event(enter(), None, None, none, PRESS), flags).unwrap(),
            b"\r"
        );
        assert_eq!(enc(event(enter(), None, None, none, RELEASE), flags), None);
        // Modificador sozinho só aparece com a flag 8.
        assert_eq!(
            enc(
                event(
                    Key::Named(NamedKey::Shift),
                    Some(KeyCode::ShiftLeft),
                    None,
                    SHIFT,
                    PRESS
                ),
                flags
            ),
            None
        );
    }

    #[test]
    fn test_flag_4_reports_shifted_and_base_layout_keys() {
        let flags = KITTY_DISAMBIGUATE | KITTY_REPORT_ALTERNATES;
        // Ctrl+Shift+A: código da tecla sem Shift, com Shift = 'A'.
        let mut input = event(
            Key::Character("A".into()),
            Some(KeyCode::KeyA),
            Some("A"),
            CTRL_SHIFT,
            PRESS,
        );
        input.unmodified_key = Some(Key::Character("a".into()));
        assert_eq!(enc(input, flags).unwrap(), b"\x1b[97:65;6u");
        // Layout russo: a tecla física Q produz 'й'; a base é 'q'.
        let input = event(
            Key::Character("й".into()),
            Some(KeyCode::KeyQ),
            Some("й"),
            CTRL,
            PRESS,
        );
        assert_eq!(enc(input, flags).unwrap(), "\x1b[1081::113;5u".as_bytes());
        // Shift+1 = '!': o código é o '1'.
        let mut input = event(
            Key::Character("!".into()),
            Some(KeyCode::Digit1),
            Some("!"),
            KeyMods { alt: true, ..SHIFT },
            PRESS,
        );
        input.unmodified_key = Some(Key::Character("1".into()));
        assert_eq!(enc(input, flags).unwrap(), b"\x1b[49:33;4u");
    }

    #[test]
    fn test_flag_8_reports_every_key_as_escape() {
        let flags = KITTY_REPORT_ALL_KEYS;
        let none = KeyMods::default();
        let a = || Key::Character("a".into());
        assert_eq!(
            enc(
                event(a(), Some(KeyCode::KeyA), Some("a"), none, PRESS),
                flags
            )
            .unwrap(),
            b"\x1b[97u"
        );
        assert_eq!(
            enc(
                event(a(), Some(KeyCode::KeyA), Some("A"), SHIFT, PRESS),
                flags
            )
            .unwrap(),
            b"\x1b[97;2u"
        );
        assert_eq!(
            enc(
                event(Key::Named(NamedKey::Enter), None, None, none, PRESS),
                flags
            )
            .unwrap(),
            b"\x1b[13u"
        );
        assert_eq!(
            enc(
                event(Key::Named(NamedKey::Tab), None, None, none, PRESS),
                flags
            )
            .unwrap(),
            b"\x1b[9u"
        );
        assert_eq!(
            enc(
                event(Key::Named(NamedKey::Backspace), None, None, none, PRESS),
                flags
            )
            .unwrap(),
            b"\x1b[127u"
        );
        assert_eq!(
            enc(
                event(
                    Key::Named(NamedKey::Space),
                    Some(KeyCode::Space),
                    Some(" "),
                    none,
                    PRESS
                ),
                flags
            )
            .unwrap(),
            b"\x1b[32u"
        );
        assert_eq!(
            enc(
                event(Key::Named(NamedKey::ArrowUp), None, None, none, PRESS),
                flags
            )
            .unwrap(),
            b"\x1b[A"
        );
        assert_eq!(
            enc(
                event(
                    Key::Named(NamedKey::Shift),
                    Some(KeyCode::ShiftLeft),
                    None,
                    SHIFT,
                    PRESS
                ),
                flags
            )
            .unwrap(),
            b"\x1b[57441;2u"
        );
        assert_eq!(
            enc(
                event(
                    Key::Named(NamedKey::Control),
                    Some(KeyCode::ControlRight),
                    None,
                    CTRL,
                    PRESS
                ),
                flags
            )
            .unwrap(),
            b"\x1b[57448;5u"
        );
        assert_eq!(
            enc(
                event(
                    Key::Named(NamedKey::CapsLock),
                    Some(KeyCode::CapsLock),
                    None,
                    none,
                    PRESS
                ),
                flags
            )
            .unwrap(),
            b"\x1b[57358u"
        );
        // Soltar sem a flag 2 não manda nada, nem com a 8.
        assert_eq!(
            enc(event(a(), Some(KeyCode::KeyA), None, none, RELEASE), flags),
            None
        );
        assert_eq!(
            enc(
                event(a(), Some(KeyCode::KeyA), None, none, RELEASE),
                flags | KITTY_REPORT_EVENTS
            )
            .unwrap(),
            b"\x1b[97;1:3u"
        );
    }

    #[test]
    fn test_flag_16_adds_associated_text_only_with_flag_8() {
        let none = KeyMods::default();
        let a = || Key::Character("a".into());
        let flags = KITTY_REPORT_ALL_KEYS | KITTY_REPORT_TEXT;
        assert_eq!(
            enc(
                event(a(), Some(KeyCode::KeyA), Some("a"), none, PRESS),
                flags
            )
            .unwrap(),
            b"\x1b[97;1;97u"
        );
        assert_eq!(
            enc(
                event(a(), Some(KeyCode::KeyA), Some("A"), SHIFT, PRESS),
                flags
            )
            .unwrap(),
            b"\x1b[97;2;65u"
        );
        assert_eq!(
            enc(
                event(
                    Key::Character("ç".into()),
                    Some(KeyCode::Semicolon),
                    Some("ç"),
                    none,
                    PRESS
                ),
                flags
            )
            .unwrap(),
            b"\x1b[231;1;231u"
        );
        // Ctrl+letra não tem texto; soltar também não.
        assert_eq!(
            enc(
                event(a(), Some(KeyCode::KeyA), Some("\x01"), CTRL, PRESS),
                flags
            )
            .unwrap(),
            b"\x1b[97;5u"
        );
        assert_eq!(
            enc(
                event(a(), Some(KeyCode::KeyA), Some("a"), none, RELEASE),
                flags | KITTY_REPORT_EVENTS
            )
            .unwrap(),
            b"\x1b[97;1:3u"
        );
        // Sem a flag 8, a 16 não muda nada.
        assert_eq!(
            enc(
                event(a(), Some(KeyCode::KeyA), Some("a"), none, PRESS),
                KITTY_DISAMBIGUATE | KITTY_REPORT_TEXT
            )
            .unwrap(),
            b"a"
        );
    }
}
