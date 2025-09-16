#!/bin/bash

modules=( ast_kind ast_print_mode decl_kind error_code goal_prec param_kind parameter_kind sort_kind symbol_kind )
#modules=( ast_kind )
# TODO: find the include path using pkg-config.
header=/usr/include/z3.h

for name in "${modules[@]}"; do
    echo Generating binding for $name...
    bindgen $header -o z3-sys/src/generated/$name.rs --rustified-enum "Z3_$name" --allowlist-type "Z3_$name"
done
