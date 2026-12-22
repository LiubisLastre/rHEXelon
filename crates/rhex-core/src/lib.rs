//! Núcleo puro de expresiones de rHEXelon.
//!
//! Esta primera fase implementa el motor matemático sin interfaz, archivos ni
//! red. El modelo numérico es el Extended de 80 bits con 64 bits de mantisa
//! (D‑010), no `f64`.
//!
//! ```
//! use rhex_core::{evaluate_text, EvalSettings};
//!
//! let settings = EvalSettings::default();
//! assert_eq!(evaluate_text("Root(2)^2-2", &settings).unwrap(), "-1.0842021724855E-19");
//! ```

#![forbid(unsafe_op_in_unsafe_fn)]

mod ast;
mod bigint;
mod column;
mod engine;
mod error;
mod extended;
mod format;
mod lexer;
mod math;
mod parser;
mod units;
mod units_data;

pub use column::{
    compute_column, normalize_column_row, ColumnComputation, ColumnOperator, ColumnRow,
    ColumnRowKind,
};
pub use engine::{
    builtin_constant_value, builtin_constants, builtin_functions, evaluate, evaluate_text,
    BuiltinFunctionInfo, EvalSettings, Session, BUILTIN_CONSTANTS, BUILTIN_FUNCTIONS,
};
pub use error::{ErrorKind, ErrorPresentation, EvalError};
pub use extended::Extended;
pub use format::{
    format_number, format_number_with_separator, format_plain_decimal, format_significant_plain,
    format_value, AngleUnit, DigitFormat, OutputBase, Presentation,
};
pub use units::{
    categories, convert, format_conversion_lines, format_conversion_lines_with, parse_amount,
    CategoryInfo, ConversionLines, UnitInfo,
};
