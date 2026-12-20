// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/torque.cc

use crate::imports::cerr;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8};
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8, op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::OS;
use crate::src::torque::copies::lib::__optional::optional::{optional_SourceFileMap, optional_SourcePosition};
use crate::src::torque::copies::lib::__vector::vector::vector_TorqueMessage;
use crate::src::torque::copies::src::base::contextual::ContextualVariable_SourceFileMap_SourceFileMap_Scope;
use crate::src::torque::source_positions::PositionAsString;
use crate::src::torque::torque_compiler::{CompileTorque_vector_string_ref, TorqueCompilerOptions, TorqueCompilerResult};
use crate::src::torque::utils::{StringEndsWith, TorqueMessage_Kind, torque_message_kind};

pub unsafe fn ErrorPrefixFor(ret: *mut string, kind: TorqueMessage_Kind) {
    match kind {
        torque_message_kind::kError => {
            string::ctor_0(ret, c"Torque Error".as_ptr(), rt::zeroed!(allocator_i8));
            return;
        }
        torque_message_kind::kLint => {
            string::ctor_0(ret, c"Lint error".as_ptr(), rt::zeroed!(allocator_i8));
            return;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn WrappedMain(argc: i32, argv: *mut *const i8) -> i32 {
    rt::large!(options, TorqueCompilerOptions);
    TorqueCompilerOptions::ctor(options);
    let _options = rt::guard(options);
    (*options).collect_language_server_data = false;
    (*options).force_assert_statements = false;
    let mut files = vector_string::__Cr_new_47bef();
    let _files = rt::guard(&raw mut files);
    let mut i: i32 = 1;
    while i < argc {
        {
            // Check for options
            let mut argument = rt::room!(string);
            string::ctor_0(&raw mut argument, *argv.offset(i as isize), rt::zeroed!(allocator_i8));
            let _argument = rt::guard(&raw mut argument);
            if op_eq_i8_char_traits_i8_allocator_i8(&raw const argument, c"-o".as_ptr()) {
                i = i.wrapping_add(1);
                string::op_assign_i8_ptr(&raw mut (*options).output_directory, *argv.offset(i as isize));
            } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const argument, c"-v8-root".as_ptr()) {
                i = i.wrapping_add(1);
                {
                    rt::temp!(t_1, string);
                    string::__Cr_op_assign_string_ref_7549b(&raw mut (*options).v8_root, {
                        string::ctor_0(t_1.p(), *argv.offset(i as isize), rt::zeroed!(allocator_i8));
                        t_1.live()
                    })
                };
            } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const argument, c"-m32".as_ptr()) {
                op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Pointer compression is incompatible with -m32.\n".as_ptr());
                OS::Abort();
            } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const argument, c"-layout-json".as_ptr()) {
                i = i.wrapping_add(1);
                string::op_assign_i8_ptr(&raw mut (*options).layout_json_path, *argv.offset(i as isize));
            } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const argument, c"-layout-positions".as_ptr()) {
                i = i.wrapping_add(1);
                string::op_assign_i8_ptr(&raw mut (*options).layout_positions_path, *argv.offset(i as isize));
            } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const argument, c"-use-cpp-layouts".as_ptr()) {
                (*options).use_cpp_layouts = true;
            } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const argument, c"-annotate-ir".as_ptr()) {
                (*options).annotate_ir = true;
            } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const argument, c"-output-rust".as_ptr()) {
                (*options).output_rust = true;
            } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const argument, c"-torque-dwarf".as_ptr()) {
                (*options).torque_dwarf = true;
            } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const argument, c"-strip-v8-root".as_ptr()) {
                (*options).strip_v8_root = true;
            } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const argument, c"-kythe-inline-metadata".as_ptr()) {
                (*options).kythe_inline_metadata = true;
            } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const argument, c"-kythe-default-corpus".as_ptr())
                && i.wrapping_add(1) < argc
            {
                i = i.wrapping_add(1);
                {
                    rt::temp!(t_2, string);
                    string::__Cr_op_assign_string_ref_7549b(&raw mut (*options).kythe_default_corpus, {
                        string::ctor_0(t_2.p(), *argv.offset(i as isize), rt::zeroed!(allocator_i8));
                        t_2.live()
                    })
                };
            } else {
                // Strip the v8-root in case it is a prefix of the file path itself.
                // This is used when building in Google3.
                if {
                    rt::temp!(t_3, string);
                    (*options).strip_v8_root
                        && op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                            {
                                string::substr(
                                    t_3.p(),
                                    &raw const argument,
                                    0,
                                    string::size(&raw const (*options).v8_root),
                                );
                                t_3.live()
                            },
                            &raw const (*options).v8_root,
                        )
                } {
                    {
                        rt::temp!(t_4, string);
                        string::__Cr_op_assign_string_ref_7549b(&raw mut argument, {
                            string::substr(
                                t_4.p(),
                                &raw const argument,
                                string::size(&raw const (*options).v8_root).wrapping_add(1),
                                usize::MAX,
                            );
                            t_4.live()
                        })
                    };
                }
                // Otherwise it's a .tq file. Remember it for compilation.
                vector_string::__Cr_emplace_back_string_string_ref_1084_b6829(&raw mut files, &raw mut argument);
                if {
                    rt::temp!(t_5, string);
                    !StringEndsWith(vector_string::__Cr_back_1f0c5(&raw mut files), {
                        string::ctor_0(t_5.p(), c".tq".as_ptr(), rt::zeroed!(allocator_i8));
                        t_5.live()
                    })
                } {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Unexpected command-line argument \"".as_ptr()),
                            vector_string::__Cr_back_1f0c5(&raw mut files),
                        ),
                        c"\", expected a .tq file.\n".as_ptr(),
                    );
                    OS::Abort();
                }
            }
        }
        i = i.wrapping_add(1);
    }
    rt::large!(result, TorqueCompilerResult);
    {
        rt::large_temp!(t_6, TorqueCompilerOptions);
        CompileTorque_vector_string_ref(result, &raw const files, {
            TorqueCompilerOptions::ctor_TorqueCompilerOptions_ref(t_6.p(), options);
            t_6.live()
        });
    }
    let _result = rt::guard(result);
    // PositionAsString requires the SourceFileMap to be set to
    // resolve the file name. Needed to report errors and lint warnings.
    let mut source_file_map_scope = rt::room!(ContextualVariable_SourceFileMap_SourceFileMap_Scope);
    ContextualVariable_SourceFileMap_SourceFileMap_Scope::ctor_SourceFileMap_ref(
        &raw mut source_file_map_scope,
        optional_SourceFileMap::__Cr_op_deref_e99a0(&raw mut (*result).source_file_map),
    );
    let _source_file_map_scope = rt::guard(&raw mut source_file_map_scope);
    for message in rt::each(
        vector_TorqueMessage::__Cr_begin_4dd73(&raw mut (*result).messages).__i_,
        vector_TorqueMessage::__Cr_end_b1571(&raw mut (*result).messages).__i_,
    ) {
        if optional_SourcePosition::__Cr_to_bool_const_85fa2(&raw const (*message).position) {
            {
                rt::temp!(t_7, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(cerr.p(), {
                        PositionAsString(
                            t_7.p(),
                            *optional_SourcePosition::op_deref_const(&raw const (*message).position),
                        );
                        t_7.live()
                    }),
                    c": ".as_ptr(),
                )
            };
        }
        {
            rt::temp!(t_8, string);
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
            )
        };
    }
    if !vector_TorqueMessage::__Cr_empty_const_be3f5(&raw const (*result).messages) {
        OS::Abort();
    }
    0
}

pub unsafe fn main_(argc: i32, argv: *mut *const i8) -> i32 { WrappedMain(argc, argv) }
