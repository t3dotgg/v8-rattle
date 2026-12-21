// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/torque-compiler.cc, src/torque/torque-compiler.h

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
use crate::src::torque::utils::{MessageBuilder, TorqueAbortCompilation, TorqueMessage, error_2, file_uri_decode};
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn construct(&self) {
        self.m().output_directory = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));

        self.m().v8_root = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));

        self.m().collect_language_server_data = false;
        self.m().collect_kythe_data = false;
        self.m().output_tsa = false;
        self.m().output_rust = false;
        self.m().force_assert_statements = false;
        self.m().force_32bit_output = false;
        self.m().annotate_ir = false;
        self.m().strip_v8_root = false;
        self.m().torque_dwarf = false;
        self.m().layout_json_path = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));

        self.m().use_cpp_layouts = false;
        self.m().layout_positions_path = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));

        self.m().kythe_inline_metadata = false;
        self.m().kythe_default_corpus = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().output_directory = string::new_copy(other.output_directory.p());

        self.m().v8_root = string::new_copy(other.v8_root.p());

        self.m().collect_language_server_data = other.collect_language_server_data;
        self.m().collect_kythe_data = other.collect_kythe_data;
        self.m().output_tsa = other.output_tsa;
        self.m().output_rust = other.output_rust;
        self.m().force_assert_statements = other.force_assert_statements;
        self.m().force_32bit_output = other.force_32bit_output;
        self.m().annotate_ir = other.annotate_ir;
        self.m().strip_v8_root = other.strip_v8_root;
        self.m().torque_dwarf = other.torque_dwarf;
        self.m().layout_json_path = string::new_copy(other.layout_json_path.p());

        self.m().use_cpp_layouts = other.use_cpp_layouts;
        self.m().layout_positions_path = string::new_copy(other.layout_positions_path.p());

        self.m().kythe_inline_metadata = other.kythe_inline_metadata;
        self.m().kythe_default_corpus = string::new_copy(other.kythe_default_corpus.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.kythe_default_corpus.destroy();
        self.layout_positions_path.destroy();
        self.layout_json_path.destroy();
        self.v8_root.destroy();
        self.output_directory.destroy();
    }
}

impl rt::Destroy for TorqueCompilerOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueCompilerOptions) { TorqueCompilerOptions::destroy(&*this) }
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
    pub unsafe fn construct(&self) {
        self.m().source_file_map = OptionalSourceFileMap::new();
        self.language_server_data.construct();
        self.m().messages = vector::<TorqueMessage, allocator<TorqueMessage>>::new();
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.source_file_map.construct_move_optional_move(other.source_file_map.p());
        self.language_server_data.construct_move(other.language_server_data.p());
        self.m().messages = vector::new_move(other.messages.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.messages.destroy_4();
        self.language_server_data.destroy();
        self.source_file_map.destroy();
    }
}

impl rt::Destroy for TorqueCompilerResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueCompilerResult) { TorqueCompilerResult::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueCompilationUnit {
    pub source_file_path: string,
    pub file_content: string,
}

pub unsafe fn read_file(ret: Ptr<OptionalStringBasicString>, path: Ptr<string>) {
    rt::local!(file_stream, ifstream);
    file_stream.construct_with_value_string(path, ios_base::IN);
    let _file_stream = rt::guard(file_stream);
    if !rt::virtual_base::<ifstream, ios>(file_stream, -3).good() {
        *ret.m() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
        return;
    }
    *ret.m() = {
        OptionalStringBasicString::from_value(Ptr::to(
            &mut rt::scoped(string::with_first::<istreambuf_iterator>(
                istreambuf_iterator::from_istream(file_stream.cast()),
                istreambuf_iterator::new(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ))
    };
}

pub unsafe fn read_and_parse_torque_file(path: Ptr<string>) {
    let source_id: SourceId = SourceFileMap::add_source(Ptr::to(&mut rt::scoped(string::new_copy(path)).0));
    rt::local!(source_id_scope, ContextualVariableScope<CurrentSourceFile, SourceId>);
    source_id_scope.construct_3(source_id);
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
    if !maybe_content.to_bool() {
        {
            rt::local!(maybe_path, OptionalStringBasicString);
            file_uri_decode(maybe_path, path.to_basic_string_view());
            let _maybe_path = rt::guard(maybe_path);
            if maybe_path.to_bool() {
                {
                    rt::temp!(t, OptionalStringBasicString);
                    maybe_content.assign_move({
                        read_file(t.p(), (*maybe_path).deref_mut());
                        t.live()
                    });
                }
            }
        }
    }
    if !maybe_content.to_bool() {
        {
            rt::temp!(t, MessageBuilder);
            {
                ({
                    error_2::<Ptr<string>, 28, _>(t.p(), Ptr::new(rt::literal(b"Cannot open file path/uri: \0")), path);
                    t.live()
                })
                .throw();
                return rt::nothing();
            }
        }
    }
    rt::ok!(parse_torque((*maybe_content).deref_mut()));
}

pub unsafe fn compile_current_ast(options: Ptr<TorqueCompilerOptions>) {
    rt::scoped!(string, output_directory = string::new_copy(options.output_directory.p()));
    rt::local!(global_context, ContextualVariableScope<GlobalContext, GlobalContext>);
    global_context.construct(ContextualVariable::<CurrentAst, Ast>::get());
    let _global_context = rt::guard(global_context);
    if options.collect_language_server_data {
        GlobalContext::set_collect_language_server_data();
    }
    if options.collect_kythe_data {
        GlobalContext::set_collect_kythe_data();
    }
    if options.force_assert_statements {
        GlobalContext::set_force_assert_statements();
    }
    if options.annotate_ir {
        GlobalContext::set_annotate_ir();
    }
    if options.output_rust {
        GlobalContext::set_output_rust();
    }
    if options.torque_dwarf {
        GlobalContext::set_torque_dwarf();
    }
    if options.kythe_inline_metadata {
        GlobalContext::set_kythe_inline_metadata();
    }
    if !options.kythe_default_corpus.empty() {
        GlobalContext::set_kythe_default_corpus(Ptr::to(
            &mut rt::scoped(string::new_copy(options.kythe_default_corpus.p())).0,
        ));
    }
    rt::local!(type_oracle, ContextualVariableScope<TypeOracle, TypeOracle>);
    type_oracle.construct();
    let _type_oracle = rt::guard(type_oracle);
    rt::local!(current_namespace, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
    current_namespace.construct::<Namespace>(GlobalContext::get_default_namespace());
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
    if !options.layout_json_path.empty() {
        rt::ok!(verify_cpp_layouts(options.layout_json_path.p()));
    }
    if options.output_tsa {
        unreachable!();
    }
    rt::local!(implementation_visitor, ImplementationVisitor);
    implementation_visitor.construct();
    let _implementation_visitor = rt::guard(implementation_visitor);
    implementation_visitor.set_dry_run(output_directory.empty());
    rt::ok!(implementation_visitor.generate_instance_types(output_directory.p()));
    if options.output_rust {
        rt::local!(rust_border, ContextualVariableScope<RustBorder, RustBorder>);
        rust_border.construct();
        let _rust_border = rt::guard(rust_border);
        rt::ok!(implementation_visitor.visit_all_declarables());
        report_all_unused_macros();
        rt::ok!(implementation_visitor.generate_rust(output_directory.p()));
        return;
    }
    rt::ok!(implementation_visitor.begin_generated_files());
    implementation_visitor.begin_debug_macros_file();
    rt::ok!(implementation_visitor.visit_all_declarables());
    report_all_unused_macros();
    rt::ok!(implementation_visitor.generate_builtin_definitions_and_interface_descriptors(output_directory.p()));
    rt::ok!(implementation_visitor.generate_bit_fields(output_directory.p()));
    rt::ok!(implementation_visitor.generate_class_definitions(output_directory.p()));
    rt::ok!(implementation_visitor.generate_class_debug_readers(output_directory.p()));
    implementation_visitor.generate_enum_verifiers(output_directory.p());
    rt::ok!(implementation_visitor.generate_exported_macros_assembler(output_directory.p()));
    rt::ok!(implementation_visitor.generate_csa_types(output_directory.p()));
    implementation_visitor.end_generated_files();
    implementation_visitor.end_debug_macros_file();
    rt::ok!(implementation_visitor.generate_implementation(output_directory.p()));
    if GlobalContext::collect_language_server_data() {
        {
            rt::temp!(t, GlobalContext);
            LanguageServerData::set_global_context({
                t.p().construct_move(ContextualVariable::<GlobalContext, GlobalContext>::get());
                t.live()
            });
        }
        {
            rt::temp!(t, TypeOracle);
            LanguageServerData::set_type_oracle({
                t.p().construct_move(ContextualVariable::<TypeOracle, TypeOracle>::get());
                t.live()
            });
        }
    }
}

pub unsafe fn compile_torque(ret: Ptr<TorqueCompilerResult>, source: Ptr<string>, options: Ptr<TorqueCompilerOptions>) {
    rt::local!(compiler_options_scope, ContextualVariableScope<CurrentCompilerOptions, TorqueCompilerOptions>);
    compiler_options_scope.construct(options);
    let _compiler_options_scope = rt::guard(compiler_options_scope);
    rt::local!(target_architecture, ContextualVariableScope<TargetArchitecture, TargetArchitecture>);
    target_architecture.construct(options.force_32bit_output);
    let _target_architecture = rt::guard(target_architecture);
    rt::local!(source_map_scope, ContextualVariableScope<SourceFileMap, SourceFileMap>);
    source_map_scope.construct_from_string(options.v8_root.p());
    let _source_map_scope = rt::guard(source_map_scope);
    rt::local!(no_file_scope, ContextualVariableScope<CurrentSourceFile, SourceId>);
    no_file_scope.construct_3(SourceFileMap::add_source(Ptr::to(
        &mut rt::scoped(string::with_value(c"dummy-filename.tq".p(), rt::zeroed!(allocator<i8>))).0,
    )));
    let _no_file_scope = rt::guard(no_file_scope);
    rt::local!(ast_scope, ContextualVariableScope<CurrentAst, Ast>);
    ast_scope.construct();
    let _ast_scope = rt::guard(ast_scope);
    rt::local!(messages_scope, ContextualVariableScopeTorqueMessages);
    messages_scope.construct_2();
    let _messages_scope = rt::guard(messages_scope);
    rt::local!(server_data_scope, ContextualVariableScope<LanguageServerData, LanguageServerData>);
    server_data_scope.construct();
    let _server_data_scope = rt::guard(server_data_scope);
    ret.construct();
    let _result = rt::guard(ret);
    'tried: {
        'caught: {
            rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
            rt::ok!(parse_torque(source), break 'caught);
            if !options.layout_json_path.empty() && options.use_cpp_layouts {
                rt::ok!(
                    import_cpp_layouts(options.layout_json_path.p(), options.layout_positions_path.p()),
                    break 'caught
                );
            }
            {
                rt::temp!(t, TorqueCompilerOptions);
                rt::ok!(
                    compile_current_ast({
                        t.p().construct_copy(options);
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
    ret.source_file_map.assign_value(ContextualVariable::<SourceFileMap, SourceFileMap>::get());
    ret.language_server_data.assign_move(ContextualVariable::<LanguageServerData, LanguageServerData>::get());
    ret.messages.assign_move_vector(ContextualVariableTorqueMessages::get());
    core::mem::forget(_result);
}

pub unsafe fn compile_torque_vector(
    ret: Ptr<TorqueCompilerResult>,
    files: Ptr<vector<string, allocator<string>>>,
    options: Ptr<TorqueCompilerOptions>,
) {
    rt::local!(compiler_options_scope, ContextualVariableScope<CurrentCompilerOptions, TorqueCompilerOptions>);
    compiler_options_scope.construct(options);
    let _compiler_options_scope = rt::guard(compiler_options_scope);
    rt::local!(target_architecture, ContextualVariableScope<TargetArchitecture, TargetArchitecture>);
    target_architecture.construct(options.force_32bit_output);
    let _target_architecture = rt::guard(target_architecture);
    rt::local!(source_map_scope, ContextualVariableScope<SourceFileMap, SourceFileMap>);
    source_map_scope.construct_from_string(options.v8_root.p());
    let _source_map_scope = rt::guard(source_map_scope);
    rt::local!(unknown_source_file_scope, ContextualVariableScope<CurrentSourceFile, SourceId>);
    unknown_source_file_scope.construct_3(SourceId::invalid());
    let _unknown_source_file_scope = rt::guard(unknown_source_file_scope);
    rt::local!(ast_scope, ContextualVariableScope<CurrentAst, Ast>);
    ast_scope.construct();
    let _ast_scope = rt::guard(ast_scope);
    rt::local!(messages_scope, ContextualVariableScopeTorqueMessages);
    messages_scope.construct_2();
    let _messages_scope = rt::guard(messages_scope);
    rt::local!(server_data_scope, ContextualVariableScope<LanguageServerData, LanguageServerData>);
    server_data_scope.construct();
    let _server_data_scope = rt::guard(server_data_scope);
    ret.construct();
    let _result = rt::guard(ret);
    'tried: {
        'caught: {
            rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
            for path in rt::each(files.begin().__i, files.end().__i) {
                rt::ok!(read_and_parse_torque_file(path), break 'caught);
            }
            if !options.layout_json_path.empty() && options.use_cpp_layouts {
                rt::ok!(
                    import_cpp_layouts(options.layout_json_path.p(), options.layout_positions_path.p()),
                    break 'caught
                );
            }
            {
                rt::temp!(t, TorqueCompilerOptions);
                rt::ok!(
                    compile_current_ast({
                        t.p().construct_copy(options);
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
    ret.source_file_map.assign_value(ContextualVariable::<SourceFileMap, SourceFileMap>::get());
    ret.language_server_data.assign_move(ContextualVariable::<LanguageServerData, LanguageServerData>::get());
    ret.messages.assign_move_vector(ContextualVariableTorqueMessages::get());
    core::mem::forget(_result);
}

pub unsafe fn compile_torque_for_kythe(
    ret: Ptr<TorqueCompilerResult>,
    units: Ptr<vector<TorqueCompilationUnit, allocator<TorqueCompilationUnit>>>,
    options: Ptr<TorqueCompilerOptions>,
    consumer: Ptr<KytheConsumer>,
) {
    rt::local!(compiler_options_scope, ContextualVariableScope<CurrentCompilerOptions, TorqueCompilerOptions>);
    compiler_options_scope.construct(options);
    let _compiler_options_scope = rt::guard(compiler_options_scope);
    rt::local!(target_architecture, ContextualVariableScope<TargetArchitecture, TargetArchitecture>);
    target_architecture.construct(options.force_32bit_output);
    let _target_architecture = rt::guard(target_architecture);
    rt::local!(source_map_scope, ContextualVariableScope<SourceFileMap, SourceFileMap>);
    source_map_scope.construct_from_string(options.v8_root.p());
    let _source_map_scope = rt::guard(source_map_scope);
    rt::local!(unknown_source_file_scope, ContextualVariableScope<CurrentSourceFile, SourceId>);
    unknown_source_file_scope.construct_3(SourceId::invalid());
    let _unknown_source_file_scope = rt::guard(unknown_source_file_scope);
    rt::local!(ast_scope, ContextualVariableScope<CurrentAst, Ast>);
    ast_scope.construct();
    let _ast_scope = rt::guard(ast_scope);
    rt::local!(messages_scope, ContextualVariableScopeTorqueMessages);
    messages_scope.construct_2();
    let _messages_scope = rt::guard(messages_scope);
    rt::local!(server_data_scope, ContextualVariableScope<LanguageServerData, LanguageServerData>);
    server_data_scope.construct();
    let _server_data_scope = rt::guard(server_data_scope);
    rt::local!(kythe_scope, ContextualVariableScope<KytheData, KytheData>);
    kythe_scope.construct();
    let _kythe_scope = rt::guard(kythe_scope);
    KytheData::set_consumer(consumer);
    ret.construct();
    let _result = rt::guard(ret);
    'tried: {
        'caught: {
            rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
            for unit in rt::each(units.begin_mut().__i, units.end_mut().__i) {
                let source_id: SourceId =
                    SourceFileMap::add_source(Ptr::to(&mut rt::scoped(string::new_copy(unit.source_file_path.p())).0));
                rt::local!(source_id_scope, ContextualVariableScope<CurrentSourceFile, SourceId>);
                source_id_scope.construct_3(source_id);
                let _source_id_scope = rt::guard(source_id_scope);
                rt::ok!(parse_torque(unit.file_content.p()), break 'caught);
            }
            {
                rt::temp!(t, TorqueCompilerOptions);
                rt::ok!(
                    compile_current_ast({
                        t.p().construct_copy(options);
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
    ret.source_file_map.assign_value(ContextualVariable::<SourceFileMap, SourceFileMap>::get());
    ret.language_server_data.assign_move(ContextualVariable::<LanguageServerData, LanguageServerData>::get());
    ret.messages.assign_move_vector(ContextualVariableTorqueMessages::get());
    core::mem::forget(_result);
}
