//! Modelo de los menús de la ventana principal.
//!
//! La vista y la navegación por teclado comparten estas listas para que el
//! elemento resaltado sea siempre el que se ejecuta con Intro.

use crate::app::Message;
use rhex_core::{AngleUnit, OutputBase};

/// Menú desplegable de la ventana principal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuKind {
    /// Archivo.
    File,
    /// Edición.
    Edit,
    /// Herramientas.
    Tools,
    /// Opciones.
    Options,
    /// Ayuda.
    Help,
    /// Selector de decimales de la cinta de estado.
    Digits,
}

impl MenuKind {
    /// Número de acciones seleccionables con el teclado.
    pub(crate) const fn len(self) -> usize {
        match self {
            Self::File => FILE_ACTIONS.len(),
            Self::Edit => EDIT_ACTIONS.len(),
            Self::Tools => TOOLS_ACTIONS.len(),
            Self::Options => OPTIONS_ACTIONS.len(),
            Self::Help => HELP_ACTIONS.len(),
            Self::Digits => 8,
        }
    }

    /// Indica si el menú pertenece a la barra superior.
    pub(crate) const fn is_top_level(self) -> bool {
        !matches!(self, Self::Digits)
    }

    /// Devuelve el menú siguiente o anterior de la barra superior.
    pub(crate) fn cycle(self, delta: i32) -> Option<Self> {
        let position = (match self {
            Self::File => Some(0),
            Self::Edit => Some(1),
            Self::Tools => Some(2),
            Self::Options => Some(3),
            Self::Help => Some(4),
            Self::Digits => None,
        })?;
        Some(match (position + delta).rem_euclid(5) {
            0 => Self::File,
            1 => Self::Edit,
            2 => Self::Tools,
            3 => Self::Options,
            _ => Self::Help,
        })
    }

    /// Acción seleccionable en una posición, o `None` si no existe.
    pub(crate) fn action_at(self, index: usize) -> Option<MenuAction> {
        let actions: &[MenuAction] = match self {
            Self::File => &FILE_ACTIONS,
            Self::Edit => &EDIT_ACTIONS,
            Self::Tools => &TOOLS_ACTIONS,
            Self::Options => &OPTIONS_ACTIONS,
            Self::Help => &HELP_ACTIONS,
            Self::Digits => return None,
        };
        actions.get(index).copied()
    }
}

/// Acción que puede ejecutar un menú desplegable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MenuAction {
    ExitApplication,
    Undo,
    Redo,
    OpenPrompter,
    CarryResult,
    AddHistory,
    OpenHistory,
    ImproveExpression,
    Clear,
    OpenFunctionsManager,
    OpenVariablesManager,
    SetBase(OutputBase),
    SetAngle(AngleUnit),
    OpenUnitsConverter,
    OpenColumnOfNumbers,
    OpenSettings,
    ToggleAlwaysOnTop,
    ToggleHelp,
    OpenAbout,
}

impl MenuAction {
    /// Mensaje que ejecuta la acción al pulsarla o confirmarla con Intro.
    pub(crate) const fn message(self) -> Message {
        match self {
            Self::ExitApplication => Message::ExitApplication,
            Self::Undo => Message::Undo,
            Self::Redo => Message::Redo,
            Self::OpenPrompter => Message::OpenPrompter,
            Self::CarryResult => Message::CarryResult,
            Self::AddHistory => Message::AddHistory,
            Self::OpenHistory => Message::OpenHistory,
            Self::ImproveExpression => Message::ImproveExpression,
            Self::Clear => Message::Clear,
            Self::OpenFunctionsManager => Message::OpenFunctionsManager,
            Self::OpenVariablesManager => Message::OpenVariablesManager,
            Self::SetBase(base) => Message::SetBase(base),
            Self::SetAngle(angle) => Message::SetAngle(angle),
            Self::OpenUnitsConverter => Message::OpenUnitsConverter,
            Self::OpenColumnOfNumbers => Message::OpenColumnOfNumbers,
            Self::OpenSettings => Message::OpenSettings,
            Self::ToggleAlwaysOnTop => Message::ToggleAlwaysOnTop,
            Self::ToggleHelp => Message::ToggleHelp,
            Self::OpenAbout => Message::OpenAbout,
        }
    }
}

pub(crate) const FILE_ACTIONS: [MenuAction; 1] = [MenuAction::ExitApplication];

/// Orden de las acciones de Edición: primero la columna izquierda y después
/// las funciones y los selectores de la columna derecha.
pub(crate) const EDIT_ACTIONS: [MenuAction; 17] = [
    MenuAction::Undo,
    MenuAction::Redo,
    MenuAction::OpenPrompter,
    MenuAction::CarryResult,
    MenuAction::AddHistory,
    MenuAction::OpenHistory,
    MenuAction::ImproveExpression,
    MenuAction::Clear,
    MenuAction::OpenFunctionsManager,
    MenuAction::OpenVariablesManager,
    MenuAction::SetBase(OutputBase::Binary),
    MenuAction::SetBase(OutputBase::Octal),
    MenuAction::SetBase(OutputBase::Decimal),
    MenuAction::SetBase(OutputBase::Hexadecimal),
    MenuAction::SetAngle(AngleUnit::Degrees),
    MenuAction::SetAngle(AngleUnit::Radians),
    MenuAction::SetAngle(AngleUnit::Gradians),
];

pub(crate) const TOOLS_ACTIONS: [MenuAction; 2] = [
    MenuAction::OpenUnitsConverter,
    MenuAction::OpenColumnOfNumbers,
];

pub(crate) const OPTIONS_ACTIONS: [MenuAction; 2] =
    [MenuAction::OpenSettings, MenuAction::ToggleAlwaysOnTop];

pub(crate) const HELP_ACTIONS: [MenuAction; 2] = [MenuAction::ToggleHelp, MenuAction::OpenAbout];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn las_acciones_de_edicion_siguen_el_orden_visual() {
        assert_eq!(MenuKind::Edit.len(), EDIT_ACTIONS.len());
        assert_eq!(MenuKind::Edit.action_at(0), Some(MenuAction::Undo));
        assert_eq!(MenuKind::Edit.action_at(7), Some(MenuAction::Clear));
        assert_eq!(
            MenuKind::Edit.action_at(8),
            Some(MenuAction::OpenFunctionsManager)
        );
        assert_eq!(
            MenuKind::Edit.action_at(13),
            Some(MenuAction::SetBase(OutputBase::Hexadecimal))
        );
        assert_eq!(
            MenuKind::Edit.action_at(16),
            Some(MenuAction::SetAngle(AngleUnit::Gradians))
        );
        assert_eq!(MenuKind::Edit.action_at(EDIT_ACTIONS.len()), None);
        assert_eq!(MenuKind::Digits.action_at(0), None);
    }

    #[test]
    fn el_recorrido_horizontal_de_menus_da_la_vuelta() {
        assert_eq!(MenuKind::File.cycle(-1), Some(MenuKind::Help));
        assert_eq!(MenuKind::Help.cycle(1), Some(MenuKind::File));
        assert_eq!(MenuKind::File.cycle(1), Some(MenuKind::Edit));
        assert_eq!(MenuKind::Edit.cycle(-1), Some(MenuKind::File));
        assert_eq!(MenuKind::Digits.cycle(1), None);
    }
}
