// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/torque-compiler.cc, src/torque/torque-compiler.h

use crate::copies::lib::istream::istream;
use crate::include::v8_maybe::Destroy;
use crate::lib::fstream::ifstream;
use crate::lib::ios::{ios, ios_base};
use crate::lib::iterator::istreambuf_iterator;
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalSourceFileMap, OptionalStringBasicString};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::contextual::{
    ContextualVariable, ContextualVariableScope, ContextualVariableScopeTorqueMessages,
    ContextualVariableTorqueMessages,
};
use crate::src::base::logging::unreachable;
use crate::src::torque::ast::{Ast, CurrentAst};
use crate::src::torque::declarable::{CurrentScope, Namespace, Scope};
use crate::src::torque::declaration_visitor::{DeclarationVisitor, PredeclarationVisitor};
use crate::src::torque::global_context::{GlobalContext, TargetArchitecture};
use crate::src::torque::implementation_visitor::{ImplementationVisitor, report_all_unused_macros};
use crate::src::torque::kythe_data::{KytheConsumer, KytheData};
use crate::src::torque::layout_loader::{import_cpp_layouts, verify_cpp_layouts};
use crate::src::torque::rust_generator::RustBorder;
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::{CurrentSourceFile, SourceFileMap, SourceId};
use crate::src::torque::torque_parser::parse_torque;
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::utils::{MessageBuilder, TorqueAbortCompilation, TorqueMessage, error_i8_5, file_uri_decode};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueCompilerOptions {
    pub output_directory: string,
    pub v8_root: string,
    pub collect_language_server_data: bool,
    pub collect_kythe_data: bool,
    pub output_tsa: bool,
    /// Writes the macros and builtins as Rust, and nothing else.
    pub output_rust: bool,
    /// dcheck(...) are only generated for debug builds. To provide
    /// language server support for statements inside dchecks, this flag
    /// can force generate them.
    pub force_assert_statements: bool,
    /// Forge (Google3) can only run 64-bit executables. As Torque runs as part
    /// of the build process, we need a "cross-compile" mode when we target 32-bit
    /// architectures. Note that this does not needed in Chromium/V8 land, since we
    /// always build with the same bit width as the target architecture.
    pub force_32bit_output: bool,
    /// Adds extra comments in output that show Torque intermediate representation.
    pub annotate_ir: bool,
    /// Strips the v8-root in case the source path contains it as a prefix.
    pub strip_v8_root: bool,
    /// Generates DWARF line info for Torque files.
    pub torque_dwarf: bool,
    /// Path to the metagen layout JSON (layouts.json). When set, the C++
    /// layouts it describes are verified against the Torque class layouts
    /// after type finalization; any difference is a compile error. Empty
    /// disables the check.
    pub layout_json_path: string,
    /// Takes the layouts of @cppObjectLayoutDefinition classes from the
    /// layout JSON: their .tq field blocks are replaced by fields built from
    /// the JSON records, after a strict comparison shows both describe the
    /// same layout. Off is the legacy mode, where the .tq field blocks stay
    /// authoritative and are only verified. Requires layout_json_path. This
    /// is the transition switch; the .tq field blocks will be deleted once
    /// the flag has been on by default for a while.
    pub use_cpp_layouts: bool,
    /// Optional path to the positions JSON (layout-positions.json) with
    /// per-member C++ source positions for diagnostics. The layout JSON has
    /// no positions so it only changes when a layout changes; this file
    /// changes when declaration positions change.
    pub layout_positions_path: string,
    /// Emits #pragma kythe_inline_metadata annotations in generated C++ files.
    pub kythe_inline_metadata: bool,
    pub kythe_default_corpus: string,
}

impl TorqueCompilerOptions {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).output_directory = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));

        (*this).v8_root = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));

        (*this).collect_language_server_data = false;
        (*this).collect_kythe_data = false;
        (*this).output_tsa = false;
        (*this).output_rust = false;
        (*this).force_assert_statements = false;
        (*this).force_32bit_output = false;
        (*this).annotate_ir = false;
        (*this).strip_v8_root = false;
        (*this).torque_dwarf = false;
        (*this).layout_json_path = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));

        (*this).use_cpp_layouts = false;
        (*this).layout_positions_path = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));

        (*this).kythe_inline_metadata = false;
        (*this).kythe_default_corpus = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        (*this).output_directory = string::new_copy(&raw const (*other).output_directory);

        (*this).v8_root = string::new_copy(&raw const (*other).v8_root);

        (*this).collect_language_server_data = (*other).collect_language_server_data;
        (*this).collect_kythe_data = (*other).collect_kythe_data;
        (*this).output_tsa = (*other).output_tsa;
        (*this).output_rust = (*other).output_rust;
        (*this).force_assert_statements = (*other).force_assert_statements;
        (*this).force_32bit_output = (*other).force_32bit_output;
        (*this).annotate_ir = (*other).annotate_ir;
        (*this).strip_v8_root = (*other).strip_v8_root;
        (*this).torque_dwarf = (*other).torque_dwarf;
        (*this).layout_json_path = string::new_copy(&raw const (*other).layout_json_path);

        (*this).use_cpp_layouts = (*other).use_cpp_layouts;
        (*this).layout_positions_path = string::new_copy(&raw const (*other).layout_positions_path);

        (*this).kythe_inline_metadata = (*other).kythe_inline_metadata;
        (*this).kythe_default_corpus = string::new_copy(&raw const (*other).kythe_default_corpus);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).kythe_default_corpus);
        string::destroy(&raw mut (*this).layout_positions_path);
        string::destroy(&raw mut (*this).layout_json_path);
        string::destroy(&raw mut (*this).v8_root);
        string::destroy(&raw mut (*this).output_directory);
    }
}

rt::forward!(TorqueCompilerOptions as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for TorqueCompilerOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueCompilerOptions) { TorqueCompilerOptions::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentCompilerOptions {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueCompilerResult {
    /// Map translating SourceIds to filenames. This field is
    /// set on errors, so the SourcePosition of the error can be
    /// resolved.
    pub source_file_map: OptionalSourceFileMap,
    /// Eagerly collected data needed for the LanguageServer.
    /// Set the corresponding options flag to enable.
    pub language_server_data: LanguageServerData,
    /// Errors collected during compilation.
    pub messages: vector<TorqueMessage, allocator<TorqueMessage>>,
}

impl TorqueCompilerResult {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).source_file_map = OptionalSourceFileMap::new();
        LanguageServerData::construct(&raw mut (*this).language_server_data);
        (*this).messages = vector::<TorqueMessage, allocator<TorqueMessage>>::new();
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        OptionalSourceFileMap::construct_move_optional_move(
            &raw mut (*this).source_file_map,
            &raw mut (*other).source_file_map,
        );
        LanguageServerData::construct_move(
            &raw mut (*this).language_server_data,
            &raw mut (*other).language_server_data,
        );
        (*this).messages = vector::<TorqueMessage, allocator<TorqueMessage>>::new_move(&raw mut (*other).messages);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<TorqueMessage, allocator<TorqueMessage>>::destroy_4(&raw mut (*this).messages);
        LanguageServerData::destroy(&raw mut (*this).language_server_data);
        OptionalSourceFileMap::destroy(&raw mut (*this).source_file_map);
    }
}

impl rt::Destroy for TorqueCompilerResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueCompilerResult) { TorqueCompilerResult::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueCompilationUnit {
    pub source_file_path: string,
    pub file_content: string,
}

pub unsafe fn read_file(ret: *mut OptionalStringBasicString, path: *const string) {
    rt::local!(file_stream, ifstream);
    ifstream::construct_with_s_string(file_stream, path, ios_base::IN);
    let _file_stream = rt::guard(file_stream);
    if !ios::good(rt::virtual_base_const::<ifstream, ios>(file_stream, -3)) {
        *ret = OptionalStringBasicString::from_nullopt_t(NULLOPT);
        return;
    }
    *ret = {
        OptionalStringBasicString::from_v(
            &mut rt::scoped(string::with_first_i8_2(
                istreambuf_iterator::from_istream(file_stream as *mut istream),
                istreambuf_iterator::new(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        )
    };
}

pub unsafe fn read_and_parse_torque_file(path: *const string) {
    let source_id: SourceId = SourceFileMap::add_source(&mut rt::scoped(string::new_copy(path)).0);
    rt::local!(source_id_scope, ContextualVariableScope<CurrentSourceFile, SourceId>);
    ContextualVariableScope::<CurrentSourceFile, SourceId>::construct_5(source_id_scope, source_id);
    let _source_id_scope = rt::guard(source_id_scope);
    // path might be either a normal file path or an encoded URI.
    rt::local!(maybe_content, OptionalStringBasicString);
    {
        rt::temp!(t, string);
        read_file(maybe_content, {
            SourceFileMap::absolute_path(t.p(), source_id);
            t.live()
        });
    }
    let _maybe_content = rt::guard(maybe_content);
    if !OptionalStringBasicString::to_bool(maybe_content) {
        {
            rt::local!(maybe_path, OptionalStringBasicString);
            file_uri_decode(maybe_path, string::to_string_view(path));
            let _maybe_path = rt::guard(maybe_path);
            if OptionalStringBasicString::to_bool(maybe_path) {
                {
                    rt::temp!(t, OptionalStringBasicString);
                    OptionalStringBasicString::assign_move_string_basic_string(maybe_content, {
                        read_file(t.p(), OptionalStringBasicString::deref_mut(maybe_path));
                        t.live()
                    });
                }
            }
        }
    }
    if !OptionalStringBasicString::to_bool(maybe_content) {
        {
            rt::temp!(t, MessageBuilder);
            {
                MessageBuilder::throw({
                    error_i8_5::<28, *const string, *const string>(
                        t.p(),
                        rt::literal(b"Cannot open file path/uri: \0"),
                        path,
                    );
                    t.live()
                });
                return rt::nothing();
            }
        }
    }
    rt::ok!(parse_torque(OptionalStringBasicString::deref_mut(maybe_content)));
}

pub unsafe fn compile_current_ast(options: *mut TorqueCompilerOptions) {
    rt::scoped!(string, output_directory = string::new_copy(&raw const (*options).output_directory));
    rt::local!(global_context, ContextualVariableScope<GlobalContext, GlobalContext>);
    ContextualVariableScope::<GlobalContext, GlobalContext>::construct(
        global_context,
        ContextualVariable::<CurrentAst, Ast>::get(),
    );
    let _global_context = rt::guard(global_context);
    if (*options).collect_language_server_data {
        GlobalContext::set_collect_language_server_data();
    }
    if (*options).collect_kythe_data {
        GlobalContext::set_collect_kythe_data();
    }
    if (*options).force_assert_statements {
        GlobalContext::set_force_assert_statements();
    }
    if (*options).annotate_ir {
        GlobalContext::set_annotate_ir();
    }
    if (*options).output_rust {
        GlobalContext::set_output_rust();
    }
    if (*options).torque_dwarf {
        GlobalContext::set_torque_dwarf();
    }
    if (*options).kythe_inline_metadata {
        GlobalContext::set_kythe_inline_metadata();
    }
    if !string::empty(&raw const (*options).kythe_default_corpus) {
        GlobalContext::set_kythe_default_corpus(
            &mut rt::scoped(string::new_copy(&raw const (*options).kythe_default_corpus)).0,
        );
    }
    rt::local!(type_oracle, ContextualVariableScope<TypeOracle, TypeOracle>);
    ContextualVariableScope::<TypeOracle, TypeOracle>::construct_4(type_oracle);
    let _type_oracle = rt::guard(type_oracle);
    rt::local!(current_namespace, ContextualVariableScope<CurrentScope, *mut Scope>);
    ContextualVariableScope::<CurrentScope, *mut Scope>::construct::<Namespace>(
        current_namespace,
        GlobalContext::get_default_namespace(),
    );
    let _current_namespace = rt::guard(current_namespace);
    // Two-step process of predeclaration + resolution allows to resolve type
    // declarations independent of the order they are given.
    rt::ok!(PredeclarationVisitor::predeclare(GlobalContext::ast()));
    rt::ok!(PredeclarationVisitor::resolve_predeclarations());
    // Process other declarations.
    rt::ok!(DeclarationVisitor::visit(GlobalContext::ast()));
    // A class types' fields are resolved here, which allows two class fields to
    // mutually refer to each others.
    rt::ok!(TypeOracle::finalize_aggregate_types());
    // With all class layouts finalized, cross-check them against the C++
    // layouts in the metagen layout JSON.
    if !string::empty(&raw const (*options).layout_json_path) {
        rt::ok!(verify_cpp_layouts(&raw const (*options).layout_json_path));
    }
    if (*options).output_tsa {
        unreachable!();
    }
    rt::local!(implementation_visitor, ImplementationVisitor);
    ImplementationVisitor::construct(implementation_visitor);
    let _implementation_visitor = rt::guard(implementation_visitor);
    ImplementationVisitor::set_dry_run(implementation_visitor, string::empty(&raw const output_directory));
    rt::ok!(ImplementationVisitor::generate_instance_types(implementation_visitor, &raw const output_directory));
    if (*options).output_rust {
        rt::local!(rust_border, ContextualVariableScope<RustBorder, RustBorder>);
        ContextualVariableScope::<RustBorder, RustBorder>::construct_2(rust_border);
        let _rust_border = rt::guard(rust_border);
        rt::ok!(ImplementationVisitor::visit_all_declarables(implementation_visitor));
        report_all_unused_macros();
        rt::ok!(ImplementationVisitor::generate_rust(implementation_visitor, &raw const output_directory));
        return;
    }
    rt::ok!(ImplementationVisitor::begin_generated_files(implementation_visitor));
    ImplementationVisitor::begin_debug_macros_file(implementation_visitor);
    rt::ok!(ImplementationVisitor::visit_all_declarables(implementation_visitor));
    report_all_unused_macros();
    rt::ok!(ImplementationVisitor::generate_builtin_definitions_and_interface_descriptors(
        implementation_visitor,
        &raw const output_directory
    ));
    rt::ok!(ImplementationVisitor::generate_bit_fields(implementation_visitor, &raw const output_directory));
    rt::ok!(ImplementationVisitor::generate_class_definitions(implementation_visitor, &raw const output_directory));
    rt::ok!(ImplementationVisitor::generate_class_debug_readers(implementation_visitor, &raw const output_directory));
    ImplementationVisitor::generate_enum_verifiers(implementation_visitor, &raw const output_directory);
    rt::ok!(ImplementationVisitor::generate_exported_macros_assembler(
        implementation_visitor,
        &raw const output_directory
    ));
    rt::ok!(ImplementationVisitor::generate_csa_types(implementation_visitor, &raw const output_directory));
    ImplementationVisitor::end_generated_files(implementation_visitor);
    ImplementationVisitor::end_debug_macros_file(implementation_visitor);
    rt::ok!(ImplementationVisitor::generate_implementation(implementation_visitor, &raw const output_directory));
    if GlobalContext::collect_language_server_data() {
        {
            rt::temp!(t, GlobalContext);
            LanguageServerData::set_global_context({
                GlobalContext::construct_move(t.p(), ContextualVariable::<GlobalContext, GlobalContext>::get());
                t.live()
            });
        }
        {
            rt::temp!(t, TypeOracle);
            LanguageServerData::set_type_oracle({
                TypeOracle::construct_move(t.p(), ContextualVariable::<TypeOracle, TypeOracle>::get());
                t.live()
            });
        }
    }
}

pub unsafe fn compile_torque(
    ret: *mut TorqueCompilerResult,
    source: *const string,
    options: *mut TorqueCompilerOptions,
) {
    rt::local!(compiler_options_scope, ContextualVariableScope<CurrentCompilerOptions, TorqueCompilerOptions>);
    ContextualVariableScope::<CurrentCompilerOptions, TorqueCompilerOptions>::construct(
        compiler_options_scope,
        options,
    );
    let _compiler_options_scope = rt::guard(compiler_options_scope);
    rt::local!(target_architecture, ContextualVariableScope<TargetArchitecture, TargetArchitecture>);
    ContextualVariableScope::<TargetArchitecture, TargetArchitecture>::construct(
        target_architecture,
        (*options).force_32bit_output,
    );
    let _target_architecture = rt::guard(target_architecture);
    rt::local!(source_map_scope, ContextualVariableScope<SourceFileMap, SourceFileMap>);
    ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct_from_string(
        source_map_scope,
        &raw mut (*options).v8_root,
    );
    let _source_map_scope = rt::guard(source_map_scope);
    rt::local!(no_file_scope, ContextualVariableScope<CurrentSourceFile, SourceId>);
    ContextualVariableScope::<CurrentSourceFile, SourceId>::construct_5(
        no_file_scope,
        SourceFileMap::add_source(
            &mut rt::scoped(string::with_s(c"dummy-filename.tq".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        ),
    );
    let _no_file_scope = rt::guard(no_file_scope);
    rt::local!(ast_scope, ContextualVariableScope<CurrentAst, Ast>);
    ContextualVariableScope::<CurrentAst, Ast>::construct_2(ast_scope);
    let _ast_scope = rt::guard(ast_scope);
    rt::local!(messages_scope, ContextualVariableScopeTorqueMessages);
    ContextualVariableScopeTorqueMessages::construct_3(messages_scope);
    let _messages_scope = rt::guard(messages_scope);
    rt::local!(server_data_scope, ContextualVariableScope<LanguageServerData, LanguageServerData>);
    ContextualVariableScope::<LanguageServerData, LanguageServerData>::construct_2(server_data_scope);
    let _server_data_scope = rt::guard(server_data_scope);
    TorqueCompilerResult::construct(ret);
    let _result = rt::guard(ret);
    'tried: {
        'caught: {
            rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
            rt::ok!(parse_torque(source), break 'caught);
            if !string::empty(&raw const (*options).layout_json_path) && (*options).use_cpp_layouts {
                rt::ok!(
                    import_cpp_layouts(
                        &raw const (*options).layout_json_path,
                        &raw const (*options).layout_positions_path
                    ),
                    break 'caught
                );
            }
            {
                rt::temp!(t, TorqueCompilerOptions);
                rt::ok!(
                    compile_current_ast({
                        TorqueCompilerOptions::construct_copy(t.p(), options);
                        t.live()
                    }),
                    break 'caught
                );
            }
            break 'tried;
        }
        if let Some(caught) = rt::caught::<TorqueAbortCompilation>(c"N2v88internal6torque22TorqueAbortCompilationE") {
            // Do nothing. The relevant TorqueMessage is part of the
            // TorqueMessages contextual.
            break 'tried;
        }
        return rt::nothing();
    }
    OptionalSourceFileMap::assign_v_ref_2(
        &raw mut (*ret).source_file_map,
        ContextualVariable::<SourceFileMap, SourceFileMap>::get(),
    );
    LanguageServerData::assign_move(
        &raw mut (*ret).language_server_data,
        ContextualVariable::<LanguageServerData, LanguageServerData>::get(),
    );
    vector::<TorqueMessage, allocator<TorqueMessage>>::assign_move_vector(
        &raw mut (*ret).messages,
        ContextualVariableTorqueMessages::get(),
    );
    core::mem::forget(_result);
}

pub unsafe fn compile_torque_vector(
    ret: *mut TorqueCompilerResult,
    files: *const vector<string, allocator<string>>,
    options: *mut TorqueCompilerOptions,
) {
    rt::local!(compiler_options_scope, ContextualVariableScope<CurrentCompilerOptions, TorqueCompilerOptions>);
    ContextualVariableScope::<CurrentCompilerOptions, TorqueCompilerOptions>::construct(
        compiler_options_scope,
        options,
    );
    let _compiler_options_scope = rt::guard(compiler_options_scope);
    rt::local!(target_architecture, ContextualVariableScope<TargetArchitecture, TargetArchitecture>);
    ContextualVariableScope::<TargetArchitecture, TargetArchitecture>::construct(
        target_architecture,
        (*options).force_32bit_output,
    );
    let _target_architecture = rt::guard(target_architecture);
    rt::local!(source_map_scope, ContextualVariableScope<SourceFileMap, SourceFileMap>);
    ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct_from_string(
        source_map_scope,
        &raw mut (*options).v8_root,
    );
    let _source_map_scope = rt::guard(source_map_scope);
    rt::local!(unknown_source_file_scope, ContextualVariableScope<CurrentSourceFile, SourceId>);
    ContextualVariableScope::<CurrentSourceFile, SourceId>::construct_5(unknown_source_file_scope, SourceId::invalid());
    let _unknown_source_file_scope = rt::guard(unknown_source_file_scope);
    rt::local!(ast_scope, ContextualVariableScope<CurrentAst, Ast>);
    ContextualVariableScope::<CurrentAst, Ast>::construct_2(ast_scope);
    let _ast_scope = rt::guard(ast_scope);
    rt::local!(messages_scope, ContextualVariableScopeTorqueMessages);
    ContextualVariableScopeTorqueMessages::construct_3(messages_scope);
    let _messages_scope = rt::guard(messages_scope);
    rt::local!(server_data_scope, ContextualVariableScope<LanguageServerData, LanguageServerData>);
    ContextualVariableScope::<LanguageServerData, LanguageServerData>::construct_2(server_data_scope);
    let _server_data_scope = rt::guard(server_data_scope);
    TorqueCompilerResult::construct(ret);
    let _result = rt::guard(ret);
    'tried: {
        'caught: {
            rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
            for path in rt::each(
                vector::<string, allocator<string>>::begin(files).__i,
                vector::<string, allocator<string>>::end(files).__i,
            ) {
                rt::ok!(read_and_parse_torque_file(path), break 'caught);
            }
            if !string::empty(&raw const (*options).layout_json_path) && (*options).use_cpp_layouts {
                rt::ok!(
                    import_cpp_layouts(
                        &raw const (*options).layout_json_path,
                        &raw const (*options).layout_positions_path
                    ),
                    break 'caught
                );
            }
            {
                rt::temp!(t, TorqueCompilerOptions);
                rt::ok!(
                    compile_current_ast({
                        TorqueCompilerOptions::construct_copy(t.p(), options);
                        t.live()
                    }),
                    break 'caught
                );
            }
            break 'tried;
        }
        if let Some(caught) = rt::caught::<TorqueAbortCompilation>(c"N2v88internal6torque22TorqueAbortCompilationE") {
            // Do nothing. The relevant TorqueMessage is part of the
            // TorqueMessages contextual.
            break 'tried;
        }
        return rt::nothing();
    }
    OptionalSourceFileMap::assign_v_ref_2(
        &raw mut (*ret).source_file_map,
        ContextualVariable::<SourceFileMap, SourceFileMap>::get(),
    );
    LanguageServerData::assign_move(
        &raw mut (*ret).language_server_data,
        ContextualVariable::<LanguageServerData, LanguageServerData>::get(),
    );
    vector::<TorqueMessage, allocator<TorqueMessage>>::assign_move_vector(
        &raw mut (*ret).messages,
        ContextualVariableTorqueMessages::get(),
    );
    core::mem::forget(_result);
}

pub unsafe fn compile_torque_for_kythe(
    ret: *mut TorqueCompilerResult,
    units: *mut vector<TorqueCompilationUnit, allocator<TorqueCompilationUnit>>,
    options: *mut TorqueCompilerOptions,
    consumer: *mut KytheConsumer,
) {
    rt::local!(compiler_options_scope, ContextualVariableScope<CurrentCompilerOptions, TorqueCompilerOptions>);
    ContextualVariableScope::<CurrentCompilerOptions, TorqueCompilerOptions>::construct(
        compiler_options_scope,
        options,
    );
    let _compiler_options_scope = rt::guard(compiler_options_scope);
    rt::local!(target_architecture, ContextualVariableScope<TargetArchitecture, TargetArchitecture>);
    ContextualVariableScope::<TargetArchitecture, TargetArchitecture>::construct(
        target_architecture,
        (*options).force_32bit_output,
    );
    let _target_architecture = rt::guard(target_architecture);
    rt::local!(source_map_scope, ContextualVariableScope<SourceFileMap, SourceFileMap>);
    ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct_from_string(
        source_map_scope,
        &raw mut (*options).v8_root,
    );
    let _source_map_scope = rt::guard(source_map_scope);
    rt::local!(unknown_source_file_scope, ContextualVariableScope<CurrentSourceFile, SourceId>);
    ContextualVariableScope::<CurrentSourceFile, SourceId>::construct_5(unknown_source_file_scope, SourceId::invalid());
    let _unknown_source_file_scope = rt::guard(unknown_source_file_scope);
    rt::local!(ast_scope, ContextualVariableScope<CurrentAst, Ast>);
    ContextualVariableScope::<CurrentAst, Ast>::construct_2(ast_scope);
    let _ast_scope = rt::guard(ast_scope);
    rt::local!(messages_scope, ContextualVariableScopeTorqueMessages);
    ContextualVariableScopeTorqueMessages::construct_3(messages_scope);
    let _messages_scope = rt::guard(messages_scope);
    rt::local!(server_data_scope, ContextualVariableScope<LanguageServerData, LanguageServerData>);
    ContextualVariableScope::<LanguageServerData, LanguageServerData>::construct_2(server_data_scope);
    let _server_data_scope = rt::guard(server_data_scope);
    rt::local!(kythe_scope, ContextualVariableScope<KytheData, KytheData>);
    ContextualVariableScope::<KytheData, KytheData>::construct_2(kythe_scope);
    let _kythe_scope = rt::guard(kythe_scope);
    KytheData::set_consumer(consumer);
    TorqueCompilerResult::construct(ret);
    let _result = rt::guard(ret);
    'tried: {
        'caught: {
            rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
            for unit in rt::each(
                vector::<TorqueCompilationUnit, allocator<TorqueCompilationUnit>>::begin_mut(units).__i,
                vector::<TorqueCompilationUnit, allocator<TorqueCompilationUnit>>::end_mut(units).__i,
            ) {
                let source_id: SourceId =
                    SourceFileMap::add_source(&mut rt::scoped(string::new_copy(&raw const (*unit).source_file_path)).0);
                rt::local!(source_id_scope, ContextualVariableScope<CurrentSourceFile, SourceId>);
                ContextualVariableScope::<CurrentSourceFile, SourceId>::construct_5(source_id_scope, source_id);
                let _source_id_scope = rt::guard(source_id_scope);
                rt::ok!(parse_torque(&raw const (*unit).file_content), break 'caught);
            }
            {
                rt::temp!(t, TorqueCompilerOptions);
                rt::ok!(
                    compile_current_ast({
                        TorqueCompilerOptions::construct_copy(t.p(), options);
                        t.live()
                    }),
                    break 'caught
                );
            }
            break 'tried;
        }
        if let Some(caught) = rt::caught::<TorqueAbortCompilation>(c"N2v88internal6torque22TorqueAbortCompilationE") {
            // Do nothing. The relevant TorqueMessage is part of the
            // TorqueMessages contextual.
            break 'tried;
        }
        return rt::nothing();
    }
    OptionalSourceFileMap::assign_v_ref_2(
        &raw mut (*ret).source_file_map,
        ContextualVariable::<SourceFileMap, SourceFileMap>::get(),
    );
    LanguageServerData::assign_move(
        &raw mut (*ret).language_server_data,
        ContextualVariable::<LanguageServerData, LanguageServerData>::get(),
    );
    vector::<TorqueMessage, allocator<TorqueMessage>>::assign_move_vector(
        &raw mut (*ret).messages,
        ContextualVariableTorqueMessages::get(),
    );
    core::mem::forget(_result);
}
