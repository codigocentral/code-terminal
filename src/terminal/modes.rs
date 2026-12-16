/// Modos de cursor keys
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum CursorKeysMode {
    /// Modo normal (cursor keys enviam ESC [ A/B/C/D)
    #[default]
    Normal,
    /// Modo aplicativo (cursor keys enviam ESC O A/B/C/D)
    Application,
}

/// Modo de colunas
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum ColumnMode {
    /// 80 colunas (padrão)
    #[default]
    Columns80,
    /// 132 colunas
    Columns132,
}

/// Estado dos modos de terminal
#[derive(Clone, Debug, Default)]
pub struct TerminalModes {
    /// DECCKM - Cursor Keys Mode
    pub cursor_keys: CursorKeysMode,
    /// DECCOLM - Column Mode
    pub columns: ColumnMode,
    /// DECTCEM - Show cursor
    pub show_cursor: bool,
    /// Alternate Screen Buffer ativo
    pub alternate_buffer: bool,
    /// Bracketed Paste Mode
    pub bracketed_paste: bool,
    /// Auto wrap mode
    pub auto_wrap: bool,
    /// Insert mode
    pub insert_mode: bool,
    /// Origin mode
    pub origin_mode: bool,
    /// Mouse tracking mode
    pub mouse_mode: MouseMode,
    /// Coordenadas do mouse no formato SGR (1006)
    pub sgr_mouse: bool,
    /// Avisar o programa quando a janela ganha/perde foco (1004)
    pub focus_events: bool,
    /// LNM: LF também volta à coluna 0
    pub linefeed_newline: bool,
    /// Teclado numérico em modo aplicação (DECKPAM)
    pub application_keypad: bool,
    /// Forma do cursor pedida pelo programa (DECSCUSR); `None` usa a configuração
    pub cursor_shape: Option<CursorShapeMode>,
    /// Protocolo de teclado do kitty (`CSI > flags u`): uma pilha por tela
    pub kitty_keyboard: KittyKeyboard,
}

/// Flags do protocolo de teclado do kitty que este terminal entende: todas as
/// cinco. 1 tira a ambiguidade (Esc, Ctrl/Alt+tecla e Enter/Tab/Backspace com
/// modificador viram `CSI código ; modificadores u`), 2 relata repetir e
/// soltar, 4 as teclas alternativas, 8 manda toda tecla como escape e 16 o
/// texto associado. A consulta `CSI ? u` responde o que está em vigor.
pub const KITTY_KEYBOARD_SUPPORTED: u8 = 0b1_1111;

/// Quantas entradas cada pilha guarda; a mais antiga sai quando enche (a
/// especificação pede um limite para um programa não crescer a pilha à toa).
const KITTY_STACK_LIMIT: usize = 16;

/// Pilhas de flags do protocolo de teclado do kitty, uma para a tela
/// principal e outra para a alternativa, como a especificação pede: o vim na
/// tela alternativa empilha e desempilha sem mexer no que o shell pediu.
/// Pilha vazia = flags 0 = teclado tradicional do xterm.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KittyKeyboard {
    main: Vec<u8>,
    alternate: Vec<u8>,
}

impl KittyKeyboard {
    fn stack(&mut self, alternate: bool) -> &mut Vec<u8> {
        if alternate {
            &mut self.alternate
        } else {
            &mut self.main
        }
    }

    /// Flags em vigor na tela (topo da pilha; 0 com a pilha vazia).
    pub fn flags(&self, alternate: bool) -> u8 {
        let stack = if alternate {
            &self.alternate
        } else {
            &self.main
        };
        stack.last().copied().unwrap_or(0)
    }

    /// `CSI > flags u`: empilha.
    pub fn push(&mut self, alternate: bool, flags: u8) {
        let stack = self.stack(alternate);
        if stack.len() >= KITTY_STACK_LIMIT {
            stack.remove(0);
        }
        stack.push(flags & KITTY_KEYBOARD_SUPPORTED);
    }

    /// `CSI < n u`: desempilha `n` entradas (no mínimo 1). Tirar mais do que
    /// há esvazia a pilha e volta ao teclado tradicional.
    pub fn pop(&mut self, alternate: bool, count: usize) {
        let stack = self.stack(alternate);
        let keep = stack.len().saturating_sub(count.max(1));
        stack.truncate(keep);
    }

    /// `CSI = flags ; modo u`: muda o topo da pilha. Modo 1 troca, 2 liga os
    /// bits dados e 3 desliga os bits dados. Pilha vazia ganha uma entrada.
    pub fn set(&mut self, alternate: bool, flags: u8, mode: usize) {
        let flags = flags & KITTY_KEYBOARD_SUPPORTED;
        let stack = self.stack(alternate);
        if stack.is_empty() {
            stack.push(0);
        }
        if let Some(top) = stack.last_mut() {
            *top = match mode {
                2 => *top | flags,
                3 => *top & !flags,
                _ => flags,
            };
        }
    }

    /// A tela alternativa começa sem flags a cada vez que é aberta.
    pub fn clear_alternate(&mut self) {
        self.alternate.clear();
    }
}

/// Forma do cursor pedida via DECSCUSR (`CSI n SP q`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorShapeMode {
    Block,
    Underline,
    Bar,
}

impl CursorShapeMode {
    /// Converte o parâmetro do DECSCUSR (0/1/2 bloco, 3/4 sublinhado, 5/6 barra).
    pub fn from_param(param: usize) -> Option<Self> {
        match param {
            1 | 2 => Some(Self::Block),
            3 | 4 => Some(Self::Underline),
            5 | 6 => Some(Self::Bar),
            _ => None,
        }
    }

    /// Nome usado na configuração (`cursor_style`).
    pub fn as_style(self) -> &'static str {
        match self {
            Self::Block => "block",
            Self::Underline => "underline",
            Self::Bar => "bar",
        }
    }
}

impl TerminalModes {
    /// Cria estado padrão
    pub fn new() -> Self {
        Self {
            cursor_keys: CursorKeysMode::Normal,
            columns: ColumnMode::Columns80,
            show_cursor: true,
            alternate_buffer: false,
            bracketed_paste: false,
            auto_wrap: true,
            insert_mode: false,
            origin_mode: false,
            mouse_mode: MouseMode::None,
            sgr_mouse: false,
            focus_events: false,
            linefeed_newline: false,
            application_keypad: false,
            cursor_shape: None,
            kitty_keyboard: KittyKeyboard::default(),
        }
    }

    /// Flags do protocolo de teclado do kitty na tela em uso.
    pub fn kitty_keyboard_flags(&self) -> u8 {
        self.kitty_keyboard.flags(self.alternate_buffer)
    }

    /// Reseta para estado padrão
    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

/// Modos de tracking de mouse
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum MouseMode {
    /// Mouse desabilitado
    #[default]
    None,
    /// X10 compatibility mode
    X10,
    /// VT200 tracking
    VT200,
    /// VT200 highlight tracking
    VT200Highlight,
    /// Button event tracking
    ButtonEvent,
    /// Any event tracking
    AnyEvent,
}

/// Estado do alternate screen buffer
#[derive(Clone, Debug)]
pub struct AlternateBuffer {
    /// Células do buffer alternativo
    pub cells: Vec<Vec<crate::terminal::grid::Cell>>,
    /// Posição do cursor salva
    pub cursor: (usize, usize),
    /// Scrollback salvo
    pub scrollback: std::collections::VecDeque<Vec<crate::terminal::grid::Cell>>,
}

impl AlternateBuffer {
    /// Cria buffer alternativo com dimensões específicas
    pub fn new(cols: usize, rows: usize) -> Self {
        use crate::terminal::grid::Cell;

        Self {
            cells: vec![vec![Cell::default(); cols]; rows],
            cursor: (0, 0),
            scrollback: std::collections::VecDeque::with_capacity(10000),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_modes() {
        let modes = TerminalModes::new();
        assert!(modes.show_cursor);
        assert!(!modes.alternate_buffer);
        assert!(!modes.bracketed_paste);
        assert!(matches!(modes.cursor_keys, CursorKeysMode::Normal));
        assert!(matches!(modes.columns, ColumnMode::Columns80));
    }

    #[test]
    fn test_kitty_keyboard_stack_per_screen() {
        let mut kitty = KittyKeyboard::default();
        assert_eq!(kitty.flags(false), 0);
        kitty.push(false, 1);
        assert_eq!(kitty.flags(false), 1);
        // A tela alternativa tem pilha própria.
        assert_eq!(kitty.flags(true), 0);
        kitty.push(true, 1);
        kitty.pop(true, 1);
        assert_eq!(kitty.flags(true), 0);
        assert_eq!(kitty.flags(false), 1);
        // Pop maior que a pilha esvazia.
        kitty.push(false, 0);
        assert_eq!(kitty.flags(false), 0);
        kitty.pop(false, 1);
        assert_eq!(kitty.flags(false), 1);
        kitty.pop(false, 99);
        assert_eq!(kitty.flags(false), 0);
        // pop 0 conta como 1.
        kitty.push(false, 1);
        kitty.pop(false, 0);
        assert_eq!(kitty.flags(false), 0);
    }

    #[test]
    fn test_kitty_keyboard_masks_unsupported_flags_and_limits_stack() {
        let mut kitty = KittyKeyboard::default();
        kitty.push(false, 0b1110_0000 | 0b10);
        assert_eq!(kitty.flags(false), 0b10);
        kitty.push(false, 0b11111);
        assert_eq!(kitty.flags(false), KITTY_KEYBOARD_SUPPORTED);
        for _ in 0..100 {
            kitty.push(false, 0);
        }
        assert_eq!(kitty.main.len(), KITTY_STACK_LIMIT);
    }

    #[test]
    fn test_kitty_keyboard_set_modes() {
        let mut kitty = KittyKeyboard::default();
        kitty.set(false, 1, 1);
        assert_eq!(kitty.flags(false), 1);
        kitty.set(false, 1, 3);
        assert_eq!(kitty.flags(false), 0);
        kitty.set(false, 1, 2);
        assert_eq!(kitty.flags(false), 1);
        kitty.set(false, 0, 2);
        assert_eq!(kitty.flags(false), 1);
        kitty.set(true, 1, 1);
        kitty.clear_alternate();
        assert_eq!(kitty.flags(true), 0);
        assert_eq!(kitty.flags(false), 1);
    }

    #[test]
    fn test_modes_kitty_flags_follow_active_screen_and_reset() {
        let mut modes = TerminalModes::new();
        modes.kitty_keyboard.push(false, 1);
        assert_eq!(modes.kitty_keyboard_flags(), 1);
        modes.alternate_buffer = true;
        assert_eq!(modes.kitty_keyboard_flags(), 0);
        modes.alternate_buffer = false;
        modes.reset();
        assert_eq!(modes.kitty_keyboard_flags(), 0);
    }

    #[test]
    fn test_modes_reset() {
        let mut modes = TerminalModes::new();
        modes.show_cursor = false;
        modes.bracketed_paste = true;
        modes.reset();

        assert!(modes.show_cursor);
        assert!(!modes.bracketed_paste);
    }
}
