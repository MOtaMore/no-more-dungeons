use crate::game::constants::LOG_MAX_MESSAGES;

/// Log de mensajes del juego.
pub struct MessageLog {
    messages: Vec<LogEntry>,
    /// Contador que se incrementa con cada mensaje nuevo (para auto-scroll).
    pub generation: u64,
}

#[derive(Debug, Clone)]
pub struct LogEntry {
    pub text: String,
    pub severity: Severity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// Info general (movimiento, exploración).
    Info,
    /// Combate.
    Combat,
    /// Algo bueno (subir de nivel, curación).
    Good,
    /// Alerta/peligro (daño recibido).
    Danger,
    /// Evento del sistema (nueva planta, etc.).
    System,
}

impl MessageLog {
    pub fn new() -> Self {
        Self {
            messages: Vec::new(),
            generation: 0,
        }
    }

    pub fn add(&mut self, text: impl Into<String>, severity: Severity) {
        self.messages.push(LogEntry {
            text: text.into(),
            severity,
        });
        if self.messages.len() > LOG_MAX_MESSAGES {
            self.messages.remove(0);
        }
        self.generation += 1;
    }

    pub fn info(&mut self, text: impl Into<String>) {
        self.add(text, Severity::Info);
    }

    pub fn combat(&mut self, text: impl Into<String>) {
        self.add(text, Severity::Combat);
    }

    pub fn good(&mut self, text: impl Into<String>) {
        self.add(text, Severity::Good);
    }

    pub fn danger(&mut self, text: impl Into<String>) {
        self.add(text, Severity::Danger);
    }

    pub fn system(&mut self, text: impl Into<String>) {
        self.add(text, Severity::System);
    }

    /// Retorna los últimos `n` mensajes.
    pub fn recent(&self, n: usize) -> &[LogEntry] {
        let start = self.messages.len().saturating_sub(n);
        &self.messages[start..]
    }

    /// Retorna `n` mensajes con un offset desde el final.
    /// offset=0 muestra los más recientes, offset>0 retrocede en la historia.
    pub fn scrolled(&self, n: usize, offset: usize) -> &[LogEntry] {
        let end = self.messages.len().saturating_sub(offset);
        let start = end.saturating_sub(n);
        &self.messages[start..end]
    }

    /// Máximo offset de scroll posible para `n` líneas visibles.
    pub fn max_scroll(&self, visible_lines: usize) -> usize {
        self.messages.len().saturating_sub(visible_lines)
    }

    pub fn len(&self) -> usize {
        self.messages.len()
    }

}
