// Allow dead code in the generated module as varying versions
// of Z3 in use might mean that we don't have the exact same
// symbols available, so not all will be used by our mapping
// code.
#[allow(dead_code)]
mod ast_kind;
#[allow(dead_code)]
mod ast_print_mode;
#[allow(dead_code)]
mod decl_kind;
#[allow(dead_code)]
mod error_code;
#[allow(dead_code)]
mod goal_prec;
#[allow(dead_code)]
mod param_kind;
#[allow(dead_code)]
mod parameter_kind;
#[allow(dead_code)]
mod sort_kind;
#[allow(dead_code)]
mod symbol_kind;

pub use self::ast_kind::Z3_ast_kind;
pub use self::ast_print_mode::Z3_ast_print_mode;
pub use self::decl_kind::Z3_decl_kind;
pub use self::error_code::Z3_error_code;
pub use self::goal_prec::Z3_goal_prec;
pub use self::param_kind::Z3_param_kind;
pub use self::parameter_kind::Z3_parameter_kind;
pub use self::sort_kind::Z3_sort_kind;
pub use self::symbol_kind::Z3_symbol_kind;
