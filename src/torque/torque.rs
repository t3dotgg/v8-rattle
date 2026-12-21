// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/torque.cc

use crate::imports::cerr;
use crate::lib::memory::allocator;
use crate::lib::ostream::{print_str, print_string};
use crate::lib::string::{eq, eq_str, string};
use crate::lib::vector::vector;
use crate::src::base::contextual::ContextualVariableScope;
use crate::src::base::platform::platform::OS;
use crate::src::torque::source_positions::{SourceFileMap, position_as_string};
use crate::src::torque::torque_compiler::{TorqueCompilerOptions, TorqueCompilerResult, compile_torque_vector};
use crate::src::torque::utils::{TorqueMessageKind, string_ends_with};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn error_prefix_for(ret: Ptr<string>, kind: TorqueMessageKind) {
    match kind {
        TorqueMessageKind::Error => {
            *ret.m() = string::with_value(c"Torque Error".p(), rt::zeroed!(allocator<i8>));
        }
        TorqueMessageKind::Lint => {
            *ret.m() = string::with_value(c"Lint error".p(), rt::zeroed!(allocator<i8>));
        }
    }
}

pub unsafe fn wrapped_main(argc: i32, argv: Ptr<Ptr<i8>>) -> i32 {
    rt::local!(options, TorqueCompilerOptions);
    options.construct();
    let _options = rt::guard(options);
    options.m().collect_language_server_data = false;
    options.m().force_assert_statements = false;
    rt::scoped!(vector<string, allocator<string>>, files = vector::<string, allocator<string>>::new());
    let mut i: i32 = 1;
    while i < argc {
        {
            // Check for options
            rt::scoped!(string, argument = string::with_value(*argv.offset(i as isize), rt::zeroed!(allocator<i8>)));
            if eq_str(argument.p(), c"-o".p()) {
                i = i.wrapping_add(1);
                options.output_directory.assign_str_2(*argv.offset(i as isize));
            } else if eq_str(argument.p(), c"-v8-root".p()) {
                i = i.wrapping_add(1);
                options.v8_root.assign_move(Ptr::to(
                    &mut rt::scoped(string::with_value(*argv.offset(i as isize), rt::zeroed!(allocator<i8>))).0,
                ));
            } else if eq_str(argument.p(), c"-m32".p()) {
                print_str(cerr.p(), c"Pointer compression is incompatible with -m32.\n".p());
                OS::abort();
            } else if eq_str(argument.p(), c"-layout-json".p()) {
                i = i.wrapping_add(1);
                options.layout_json_path.assign_str_2(*argv.offset(i as isize));
            } else if eq_str(argument.p(), c"-layout-positions".p()) {
                i = i.wrapping_add(1);
                options.layout_positions_path.assign_str_2(*argv.offset(i as isize));
            } else if eq_str(argument.p(), c"-use-cpp-layouts".p()) {
                options.m().use_cpp_layouts = true;
            } else if eq_str(argument.p(), c"-annotate-ir".p()) {
                options.m().annotate_ir = true;
            } else if eq_str(argument.p(), c"-output-rust".p()) {
                options.m().output_rust = true;
            } else if eq_str(argument.p(), c"-torque-dwarf".p()) {
                options.m().torque_dwarf = true;
            } else if eq_str(argument.p(), c"-strip-v8-root".p()) {
                options.m().strip_v8_root = true;
            } else if eq_str(argument.p(), c"-kythe-inline-metadata".p()) {
                options.m().kythe_inline_metadata = true;
            } else if eq_str(argument.p(), c"-kythe-default-corpus".p()) && i.wrapping_add(1) < argc {
                i = i.wrapping_add(1);
                options.kythe_default_corpus.assign_move(Ptr::to(
                    &mut rt::scoped(string::with_value(*argv.offset(i as isize), rt::zeroed!(allocator<i8>))).0,
                ));
            } else {
                // Strip the v8-root in case it is a prefix of the file path itself.
                // This is used when building in Google3.
                if {
                    rt::temp!(t, string);
                    options.strip_v8_root
                        && eq(
                            {
                                argument.substr(t.p(), 0, options.v8_root.size());
                                t.live()
                            },
                            options.v8_root.p(),
                        )
                } {
                    {
                        rt::temp!(t, string);
                        argument.assign_move({
                            argument.substr(t.p(), options.v8_root.size().wrapping_add(1), usize::MAX);
                            t.live()
                        });
                    }
                }
                // Otherwise it's a .tq file. Remember it for compilation.
                files.emplace_back_with_arg_4::<string, _>(argument.p());
                if !string_ends_with(
                    files.back_mut(),
                    Ptr::to(&mut rt::scoped(string::with_value(c".tq".p(), rt::zeroed!(allocator<i8>))).0),
                ) {
                    print_str(
                        print_string(print_str(cerr.p(), c"Unexpected command-line argument \"".p()), files.back_mut()),
                        c"\", expected a .tq file.\n".p(),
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
        compile_torque_vector(result, files.p(), {
            t.p().construct_copy(options);
            t.live()
        });
    }
    let _result = rt::guard(result);
    // position_as_string requires the SourceFileMap to be set to
    // resolve the file name. Needed to report errors and lint warnings.
    rt::local!(source_file_map_scope, ContextualVariableScope<SourceFileMap, SourceFileMap>);
    source_file_map_scope.construct_from_source_file_map(result.source_file_map.deref_mut());
    let _source_file_map_scope = rt::guard(source_file_map_scope);
    for message in rt::each(result.messages.begin_mut().__i, result.messages.end_mut().__i) {
        if message.position.to_bool_2() {
            {
                rt::temp!(t, string);
                print_str(
                    print_string(cerr.p(), {
                        position_as_string(t.p(), *message.position.deref_2());
                        t.live()
                    }),
                    c": ".p(),
                );
            }
        }
        {
            rt::temp!(t, string);
            print_str(
                print_string(
                    print_str(
                        print_string(cerr.p(), {
                            error_prefix_for(t.p(), message.kind);
                            t.live()
                        }),
                        c": ".p(),
                    ),
                    message.message.p(),
                ),
                c"\n".p(),
            );
        }
    }
    if !result.messages.empty() {
        OS::abort();
    }
    0
}

pub unsafe fn main_(argc: i32, argv: Ptr<Ptr<i8>>) -> i32 { wrapped_main(argc, argv) }
