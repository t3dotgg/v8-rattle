// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/torque.cc

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8};
use crate::imports::cerr;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_SourceFileMap_0};
use crate::lib::__vector::vector::{vector_TorqueMessage, vector_string};
use crate::lib::string::{
    basic_string, op_eq_i8_char_traits_i8_allocator_i8, op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::src::base::contextual::ContextualVariable_Scope;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::OS;
use crate::src::torque::source_positions::{PositionAsString, SourceFileMap, SourcePosition};
use crate::src::torque::torque_compiler::{CompileTorque_vector_string_ref, TorqueCompilerOptions, TorqueCompilerResult};
use crate::src::torque::utils::{StringEndsWith, TorqueMessage_Kind, torque_message_kind};

pub unsafe fn ErrorPrefixFor(ret: *mut basic_string<i8>, kind: TorqueMessage_Kind) {
    match kind {
        torque_message_kind::kError => {
            <basic_string<i8>>::ctor_0(ret, c"Torque Error".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        torque_message_kind::kLint => {
            <basic_string<i8>>::ctor_0(ret, c"Lint error".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn WrappedMain(argc: i32, argv: *mut *const i8) -> i32 {
    rt::local!(options, TorqueCompilerOptions);
    TorqueCompilerOptions::ctor(options);
    let _options = rt::guard(options);
    (*options).collect_language_server_data = false;
    (*options).force_assert_statements = false;
    let mut files: vector_string = vector_string::new();
    let _files = rt::guard(&raw mut files);
    let mut i: i32 = 1;
    while i < argc {
        {
            // Check for options
            rt::local!(argument, basic_string<i8>);
            <basic_string<i8>>::ctor_0(argument, *argv.offset(i as isize), rt::zeroed!(allocator<i8>));
            let _argument = rt::guard(argument);
            if op_eq_i8_char_traits_i8_allocator_i8(argument, c"-o".as_ptr()) {
                i = i.wrapping_add(1);
                <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*options).output_directory, *argv.offset(i as isize));
            } else if op_eq_i8_char_traits_i8_allocator_i8(argument, c"-v8-root".as_ptr()) {
                i = i.wrapping_add(1);
                {
                    rt::temp!(t_1, basic_string<i8>);
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*options).v8_root, {
                        <basic_string<i8>>::ctor_0(t_1.p(), *argv.offset(i as isize), rt::zeroed!(allocator<i8>));
                        t_1.live()
                    });
                }
            } else if op_eq_i8_char_traits_i8_allocator_i8(argument, c"-m32".as_ptr()) {
                op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Pointer compression is incompatible with -m32.\n".as_ptr());
                OS::Abort();
            } else if op_eq_i8_char_traits_i8_allocator_i8(argument, c"-layout-json".as_ptr()) {
                i = i.wrapping_add(1);
                <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*options).layout_json_path, *argv.offset(i as isize));
            } else if op_eq_i8_char_traits_i8_allocator_i8(argument, c"-layout-positions".as_ptr()) {
                i = i.wrapping_add(1);
                <basic_string<i8>>::op_assign_i8_ptr(
                    &raw mut (*options).layout_positions_path,
                    *argv.offset(i as isize),
                );
            } else if op_eq_i8_char_traits_i8_allocator_i8(argument, c"-use-cpp-layouts".as_ptr()) {
                (*options).use_cpp_layouts = true;
            } else if op_eq_i8_char_traits_i8_allocator_i8(argument, c"-annotate-ir".as_ptr()) {
                (*options).annotate_ir = true;
            } else if op_eq_i8_char_traits_i8_allocator_i8(argument, c"-output-rust".as_ptr()) {
                (*options).output_rust = true;
            } else if op_eq_i8_char_traits_i8_allocator_i8(argument, c"-torque-dwarf".as_ptr()) {
                (*options).torque_dwarf = true;
            } else if op_eq_i8_char_traits_i8_allocator_i8(argument, c"-strip-v8-root".as_ptr()) {
                (*options).strip_v8_root = true;
            } else if op_eq_i8_char_traits_i8_allocator_i8(argument, c"-kythe-inline-metadata".as_ptr()) {
                (*options).kythe_inline_metadata = true;
            } else if op_eq_i8_char_traits_i8_allocator_i8(argument, c"-kythe-default-corpus".as_ptr())
                && i.wrapping_add(1) < argc
            {
                i = i.wrapping_add(1);
                {
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*options).kythe_default_corpus, {
                        <basic_string<i8>>::ctor_0(t_2.p(), *argv.offset(i as isize), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    });
                }
            } else {
                // Strip the v8-root in case it is a prefix of the file path itself.
                // This is used when building in Google3.
                if {
                    rt::temp!(t_3, basic_string<i8>);
                    (*options).strip_v8_root
                        && op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                            {
                                <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                                    t_3.p(),
                                    argument,
                                    0,
                                    <basic_string<i8>>::__Cr_size_const_a6eef(&raw const (*options).v8_root),
                                );
                                t_3.live()
                            },
                            &raw const (*options).v8_root,
                        )
                } {
                    {
                        rt::temp!(t_4, basic_string<i8>);
                        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(argument, {
                            <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                                t_4.p(),
                                argument,
                                <basic_string<i8>>::__Cr_size_const_a6eef(&raw const (*options).v8_root)
                                    .wrapping_add(1),
                                usize::MAX,
                            );
                            t_4.live()
                        });
                    }
                }
                // Otherwise it's a .tq file. Remember it for compilation.
                vector_string::__Cr_emplace_back_string_string_ref_1091_b6829(&raw mut files, argument);
                if {
                    rt::temp!(t_5, basic_string<i8>);
                    !StringEndsWith(vector_string::back(&raw mut files), {
                        <basic_string<i8>>::ctor_0(t_5.p(), c".tq".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    })
                } {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Unexpected command-line argument \"".as_ptr()),
                            vector_string::back(&raw mut files),
                        ),
                        c"\", expected a .tq file.\n".as_ptr(),
                    );
                    OS::Abort();
                }
            }
        }
        i = i.wrapping_add(1);
    }
    rt::local!(result, TorqueCompilerResult);
    {
        rt::temp!(t_6, TorqueCompilerOptions);
        CompileTorque_vector_string_ref(result, &raw const files, {
            TorqueCompilerOptions::ctor_TorqueCompilerOptions_ref(t_6.p(), options);
            t_6.live()
        });
    }
    let _result = rt::guard(result);
    // PositionAsString requires the SourceFileMap to be set to
    // resolve the file name. Needed to report errors and lint warnings.
    rt::local!(source_file_map_scope, ContextualVariable_Scope<SourceFileMap, SourceFileMap>);
    ContextualVariable_Scope::<SourceFileMap, SourceFileMap>::ctor_SourceFileMap_ref(
        source_file_map_scope,
        __Cr_optional_695cf::<SourceFileMap, __optional_move_base_SourceFileMap_0>::__Cr_op_deref_6c06b(
            &raw mut (*result).source_file_map,
        ),
    );
    let _source_file_map_scope = rt::guard(source_file_map_scope);
    for message in rt::each(
        vector_TorqueMessage::begin(&raw mut (*result).messages).__i_,
        vector_TorqueMessage::end(&raw mut (*result).messages).__i_,
    ) {
        if __Cr_optional_15d95::<SourcePosition>::__Cr_to_bool_const_7821f(&raw const (*message).position) {
            {
                rt::temp!(t_7, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(cerr.p(), {
                        PositionAsString(
                            t_7.p(),
                            *__Cr_optional_15d95::<SourcePosition>::__Cr_op_deref_const_b74bd(
                                &raw const (*message).position,
                            ),
                        );
                        t_7.live()
                    }),
                    c": ".as_ptr(),
                );
            }
        }
        {
            rt::temp!(t_8, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(cerr.p(), {
                            ErrorPrefixFor(t_8.p(), (*message).kind);
                            t_8.live()
                        }),
                        c": ".as_ptr(),
                    ),
                    &raw const (*message).message,
                ),
                c"\n".as_ptr(),
            );
        }
    }
    if !vector_TorqueMessage::empty(&raw const (*result).messages) {
        OS::Abort();
    }
    0
}

pub unsafe fn main_(argc: i32, argv: *mut *const i8) -> i32 { WrappedMain(argc, argv) }
