// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/torque.cc

use crate::imports::cerr;
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalSourceFileMap, optional};
use crate::lib::ostream::{print_str, print_string};
use crate::lib::string::{eq, eq_str, string};
use crate::lib::vector::vector;
use crate::src::base::contextual::ContextualVariableScope;
use crate::src::base::platform::platform::OS;
use crate::src::torque::source_positions::{SourceFileMap, SourcePosition, position_as_string};
use crate::src::torque::torque_compiler::{TorqueCompilerOptions, TorqueCompilerResult, compile_torque_vector};
use crate::src::torque::utils::{TorqueMessage, TorqueMessageKind, string_ends_with};

pub unsafe fn error_prefix_for(ret: *mut string, kind: TorqueMessageKind) {
    match kind {
        TorqueMessageKind::Error => {
            *ret = string::with_s(c"Torque Error".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        TorqueMessageKind::Lint => {
            *ret = string::with_s(c"Lint error".as_ptr(), rt::zeroed!(allocator<i8>));
        }
    }
}

pub unsafe fn wrapped_main(argc: i32, argv: *mut *const i8) -> i32 {
    rt::local!(options, TorqueCompilerOptions);
    TorqueCompilerOptions::construct(options);
    let _options = rt::guard(options);
    (*options).collect_language_server_data = false;
    (*options).force_assert_statements = false;
    rt::scoped!(vector<string, allocator<string>>, files = vector::<string, allocator<string>>::new());
    let mut i: i32 = 1;
    while i < argc {
        {
            // Check for options
            rt::scoped!(string, argument = string::with_s(*argv.offset(i as isize), rt::zeroed!(allocator<i8>)));
            if eq_str(&raw const argument, c"-o".as_ptr()) {
                i = i.wrapping_add(1);
                string::assign_str_2(&raw mut (*options).output_directory, *argv.offset(i as isize));
            } else if eq_str(&raw const argument, c"-v8-root".as_ptr()) {
                i = i.wrapping_add(1);
                string::assign_move(
                    &raw mut (*options).v8_root,
                    &mut rt::scoped(string::with_s(*argv.offset(i as isize), rt::zeroed!(allocator<i8>))).0,
                );
            } else if eq_str(&raw const argument, c"-m32".as_ptr()) {
                print_str(cerr.p(), c"Pointer compression is incompatible with -m32.\n".as_ptr());
                OS::abort();
            } else if eq_str(&raw const argument, c"-layout-json".as_ptr()) {
                i = i.wrapping_add(1);
                string::assign_str_2(&raw mut (*options).layout_json_path, *argv.offset(i as isize));
            } else if eq_str(&raw const argument, c"-layout-positions".as_ptr()) {
                i = i.wrapping_add(1);
                string::assign_str_2(&raw mut (*options).layout_positions_path, *argv.offset(i as isize));
            } else if eq_str(&raw const argument, c"-use-cpp-layouts".as_ptr()) {
                (*options).use_cpp_layouts = true;
            } else if eq_str(&raw const argument, c"-annotate-ir".as_ptr()) {
                (*options).annotate_ir = true;
            } else if eq_str(&raw const argument, c"-output-rust".as_ptr()) {
                (*options).output_rust = true;
            } else if eq_str(&raw const argument, c"-torque-dwarf".as_ptr()) {
                (*options).torque_dwarf = true;
            } else if eq_str(&raw const argument, c"-strip-v8-root".as_ptr()) {
                (*options).strip_v8_root = true;
            } else if eq_str(&raw const argument, c"-kythe-inline-metadata".as_ptr()) {
                (*options).kythe_inline_metadata = true;
            } else if eq_str(&raw const argument, c"-kythe-default-corpus".as_ptr()) && i.wrapping_add(1) < argc {
                i = i.wrapping_add(1);
                string::assign_move(
                    &raw mut (*options).kythe_default_corpus,
                    &mut rt::scoped(string::with_s(*argv.offset(i as isize), rt::zeroed!(allocator<i8>))).0,
                );
            } else {
                // Strip the v8-root in case it is a prefix of the file path itself.
                // This is used when building in Google3.
                if {
                    rt::temp!(t, string);
                    (*options).strip_v8_root
                        && eq(
                            {
                                string::substr(
                                    t.p(),
                                    &raw const argument,
                                    0,
                                    string::size(&raw const (*options).v8_root),
                                );
                                t.live()
                            },
                            &raw const (*options).v8_root,
                        )
                } {
                    {
                        rt::temp!(t, string);
                        string::assign_move(&raw mut argument, {
                            string::substr(
                                t.p(),
                                &raw const argument,
                                string::size(&raw const (*options).v8_root).wrapping_add(1),
                                usize::MAX,
                            );
                            t.live()
                        });
                    }
                }
                // Otherwise it's a .tq file. Remember it for compilation.
                vector::<string, allocator<string>>::emplace_back_20::<*mut string>(&raw mut files, &raw mut argument);
                if !string_ends_with(
                    vector::<string, allocator<string>>::back_mut(&raw mut files),
                    &rt::scoped(string::with_s(c".tq".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                ) {
                    print_str(
                        print_string(
                            print_str(cerr.p(), c"Unexpected command-line argument \"".as_ptr()),
                            vector::<string, allocator<string>>::back_mut(&raw mut files),
                        ),
                        c"\", expected a .tq file.\n".as_ptr(),
                    );
                    OS::abort();
                }
            }
        }
        i = i.wrapping_add(1);
    }
    rt::local!(result, TorqueCompilerResult);
    {
        rt::temp!(t, TorqueCompilerOptions);
        compile_torque_vector(result, &raw const files, {
            TorqueCompilerOptions::construct_copy(t.p(), options);
            t.live()
        });
    }
    let _result = rt::guard(result);
    // position_as_string requires the SourceFileMap to be set to
    // resolve the file name. Needed to report errors and lint warnings.
    rt::local!(source_file_map_scope, ContextualVariableScope<SourceFileMap, SourceFileMap>);
    ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct_from_source_file_map(
        source_file_map_scope,
        OptionalSourceFileMap::deref_mut(&raw mut (*result).source_file_map),
    );
    let _source_file_map_scope = rt::guard(source_file_map_scope);
    for message in rt::each(
        vector::<TorqueMessage, allocator<TorqueMessage>>::begin_mut(&raw mut (*result).messages).__i,
        vector::<TorqueMessage, allocator<TorqueMessage>>::end_mut(&raw mut (*result).messages).__i,
    ) {
        if optional::<SourcePosition>::to_bool_2(&raw const (*message).position) {
            {
                rt::temp!(t, string);
                print_str(
                    print_string(cerr.p(), {
                        position_as_string(t.p(), *optional::<SourcePosition>::deref_2(&raw const (*message).position));
                        t.live()
                    }),
                    c": ".as_ptr(),
                );
            }
        }
        {
            rt::temp!(t, string);
            print_str(
                print_string(
                    print_str(
                        print_string(cerr.p(), {
                            error_prefix_for(t.p(), (*message).kind);
                            t.live()
                        }),
                        c": ".as_ptr(),
                    ),
                    &raw const (*message).message,
                ),
                c"\n".as_ptr(),
            );
        }
    }
    if !vector::<TorqueMessage, allocator<TorqueMessage>>::empty(&raw const (*result).messages) {
        OS::abort();
    }
    0
}

pub unsafe fn main_(argc: i32, argv: *mut *const i8) -> i32 { wrapped_main(argc, argv) }
