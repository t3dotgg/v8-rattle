// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/torque-compiler.cc, src/torque/torque-compiler.h

use crate::copies::lib::istream::basic_istream;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::fstream::basic_ifstream;
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::iterator::istreambuf_iterator;
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalMoveBaseSourceFileMap, OptionalStringBasicString, optional_2};
use crate::lib::string::basic_string;
use crate::lib::vector::{VectorStringAllocator, VectorTorqueCompilationUnit, VectorTorqueMessage};
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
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
use crate::src::torque::utils::{MessageBuilder, TorqueAbortCompilation, TorqueMessages, error_i8_5, file_uri_decode};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueCompilerOptions {
    pub output_directory: basic_string<i8>,
    pub v8_root: basic_string<i8>,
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
    pub layout_json_path: basic_string<i8>,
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
    pub layout_positions_path: basic_string<i8>,
    /// Emits #pragma kythe_inline_metadata annotations in generated C++ files.
    pub kythe_inline_metadata: bool,
    pub kythe_default_corpus: basic_string<i8>,
}

impl TorqueCompilerOptions {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <basic_string<i8>>::construct_with_s(
            &raw mut (*this).output_directory,
            rt::EMPTY.as_ptr(),
            rt::zeroed!(allocator<i8>),
        );

        <basic_string<i8>>::construct_with_s(&raw mut (*this).v8_root, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));

        (*this).collect_language_server_data = false;
        (*this).collect_kythe_data = false;
        (*this).output_tsa = false;
        (*this).output_rust = false;
        (*this).force_assert_statements = false;
        (*this).force_32bit_output = false;
        (*this).annotate_ir = false;
        (*this).strip_v8_root = false;
        (*this).torque_dwarf = false;
        <basic_string<i8>>::construct_with_s(
            &raw mut (*this).layout_json_path,
            rt::EMPTY.as_ptr(),
            rt::zeroed!(allocator<i8>),
        );

        (*this).use_cpp_layouts = false;
        <basic_string<i8>>::construct_with_s(
            &raw mut (*this).layout_positions_path,
            rt::EMPTY.as_ptr(),
            rt::zeroed!(allocator<i8>),
        );

        (*this).kythe_inline_metadata = false;
        <basic_string<i8>>::construct_with_s(
            &raw mut (*this).kythe_default_corpus,
            rt::EMPTY.as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).output_directory, &raw const (*p1).output_directory);

        <basic_string<i8>>::construct_copy(&raw mut (*this).v8_root, &raw const (*p1).v8_root);

        (*this).collect_language_server_data = (*p1).collect_language_server_data;
        (*this).collect_kythe_data = (*p1).collect_kythe_data;
        (*this).output_tsa = (*p1).output_tsa;
        (*this).output_rust = (*p1).output_rust;
        (*this).force_assert_statements = (*p1).force_assert_statements;
        (*this).force_32bit_output = (*p1).force_32bit_output;
        (*this).annotate_ir = (*p1).annotate_ir;
        (*this).strip_v8_root = (*p1).strip_v8_root;
        (*this).torque_dwarf = (*p1).torque_dwarf;
        <basic_string<i8>>::construct_copy(&raw mut (*this).layout_json_path, &raw const (*p1).layout_json_path);

        (*this).use_cpp_layouts = (*p1).use_cpp_layouts;
        <basic_string<i8>>::construct_copy(
            &raw mut (*this).layout_positions_path,
            &raw const (*p1).layout_positions_path,
        );

        (*this).kythe_inline_metadata = (*p1).kythe_inline_metadata;
        <basic_string<i8>>::construct_copy(
            &raw mut (*this).kythe_default_corpus,
            &raw const (*p1).kythe_default_corpus,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).kythe_default_corpus);
        <basic_string<i8>>::destroy(&raw mut (*this).layout_positions_path);
        <basic_string<i8>>::destroy(&raw mut (*this).layout_json_path);
        <basic_string<i8>>::destroy(&raw mut (*this).v8_root);
        <basic_string<i8>>::destroy(&raw mut (*this).output_directory);
    }
}

impl ConstructCopy<*const TorqueCompilerOptions, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for TorqueCompilerOptions
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { TorqueCompilerOptions::construct_copy(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for TorqueCompilerOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TorqueCompilerOptions::destroy(this) }
}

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
    pub source_file_map: optional_2<SourceFileMap, OptionalMoveBaseSourceFileMap>,
    /// Eagerly collected data needed for the LanguageServer.
    /// Set the corresponding options flag to enable.
    pub language_server_data: LanguageServerData,
    /// Errors collected during compilation.
    pub messages: VectorTorqueMessage,
}

impl TorqueCompilerResult {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).source_file_map = optional_2::<SourceFileMap, OptionalMoveBaseSourceFileMap>::new();
        LanguageServerData::construct(&raw mut (*this).language_server_data);
        (*this).messages = VectorTorqueMessage::new();
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        optional_2::<SourceFileMap, OptionalMoveBaseSourceFileMap>::construct_move(
            &raw mut (*this).source_file_map,
            &raw mut (*p1).source_file_map,
        );
        LanguageServerData::construct_move(&raw mut (*this).language_server_data, &raw mut (*p1).language_server_data);
        (*this).messages = VectorTorqueMessage::new_move(&raw mut (*p1).messages);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorTorqueMessage::destroy_8(&raw mut (*this).messages);
        LanguageServerData::destroy(&raw mut (*this).language_server_data);
        optional_2::<SourceFileMap, OptionalMoveBaseSourceFileMap>::destroy(&raw mut (*this).source_file_map);
    }
}

impl rt::Destroy for TorqueCompilerResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueCompilerResult) { TorqueCompilerResult::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueCompilationUnit {
    pub source_file_path: basic_string<i8>,
    pub file_content: basic_string<i8>,
}

pub unsafe fn read_file(ret: *mut OptionalStringBasicString, path: *const basic_string<i8>) {
    rt::local!(file_stream, basic_ifstream);
    basic_ifstream::construct_with_s_string(file_stream, path, ios_base::IN);
    let _file_stream = rt::guard(file_stream);
    if !basic_ios::good(rt::virtual_base_const::<basic_ifstream, basic_ios>(file_stream, -3)) {
        *ret = OptionalStringBasicString::from_nullopt_t(NULLOPT);
        return;
    }
    {
        rt::temp!(t, basic_string<i8>);
        OptionalStringBasicString::construct_from_v(ret, {
            <basic_string<i8>>::construct_with_first_i8_2(
                t.p(),
                istreambuf_iterator::from_istream(file_stream as *mut basic_istream),
                istreambuf_iterator::new(),
                rt::zeroed!(allocator<i8>),
            );
            t.live()
        });
    }
}

pub unsafe fn read_and_parse_torque_file(path: *const basic_string<i8>) {
    let source_id: SourceId = {
        rt::temp!(t, basic_string<i8>);
        SourceFileMap::add_source({
            <basic_string<i8>>::construct_copy(t.p(), path);
            t.live()
        })
    };
    rt::local!(source_id_scope, ContextualVariableScope<CurrentSourceFile, SourceId>);
    ContextualVariableScope::<CurrentSourceFile, SourceId>::construct_6(source_id_scope, source_id);
    let _source_id_scope = rt::guard(source_id_scope);
    // path might be either a normal file path or an encoded URI.
    rt::local!(maybe_content, OptionalStringBasicString);
    {
        rt::temp!(t, basic_string<i8>);
        read_file(maybe_content, {
            SourceFileMap::absolute_path(t.p(), source_id);
            t.live()
        });
    }
    let _maybe_content = rt::guard(maybe_content);
    if !OptionalStringBasicString::to_bool(maybe_content) {
        {
            rt::local!(maybe_path, OptionalStringBasicString);
            file_uri_decode(maybe_path, <basic_string<i8>>::to_string_view(path));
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
                    error_i8_5::<28, *const basic_string<i8>, *const basic_string<i8>>(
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
    rt::local!(output_directory, basic_string<i8>);
    <basic_string<i8>>::construct_copy(output_directory, &raw const (*options).output_directory);
    let _output_directory = rt::guard(output_directory);
    rt::local!(global_context, ContextualVariableScope<GlobalContext, GlobalContext>);
    ContextualVariableScope::<GlobalContext, GlobalContext>::construct_from_ast(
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
    if !<basic_string<i8>>::empty(&raw const (*options).kythe_default_corpus) {
        {
            rt::temp!(t, basic_string<i8>);
            GlobalContext::set_kythe_default_corpus({
                <basic_string<i8>>::construct_copy(t.p(), &raw const (*options).kythe_default_corpus);
                t.live()
            });
        }
    }
    rt::local!(type_oracle, ContextualVariableScope<TypeOracle, TypeOracle>);
    ContextualVariableScope::<TypeOracle, TypeOracle>::construct_2(type_oracle);
    let _type_oracle = rt::guard(type_oracle);
    rt::local!(current_namespace, ContextualVariableScope<CurrentScope, *mut Scope>);
    ContextualVariableScope::<CurrentScope, *mut Scope>::construct_5::<Namespace>(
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
    if !<basic_string<i8>>::empty(&raw const (*options).layout_json_path) {
        rt::ok!(verify_cpp_layouts(&raw const (*options).layout_json_path));
    }
    if (*options).output_tsa {
        unreachable!();
    }
    rt::local!(implementation_visitor, ImplementationVisitor);
    ImplementationVisitor::construct(implementation_visitor);
    let _implementation_visitor = rt::guard(implementation_visitor);
    ImplementationVisitor::set_dry_run(implementation_visitor, <basic_string<i8>>::empty(output_directory));
    rt::ok!(ImplementationVisitor::generate_instance_types(implementation_visitor, output_directory));
    if (*options).output_rust {
        rt::local!(rust_border, ContextualVariableScope<RustBorder, RustBorder>);
        ContextualVariableScope::<RustBorder, RustBorder>::construct_3(rust_border);
        let _rust_border = rt::guard(rust_border);
        rt::ok!(ImplementationVisitor::visit_all_declarables(implementation_visitor));
        report_all_unused_macros();
        rt::ok!(ImplementationVisitor::generate_rust(implementation_visitor, output_directory));
        return;
    }
    rt::ok!(ImplementationVisitor::begin_generated_files(implementation_visitor));
    ImplementationVisitor::begin_debug_macros_file(implementation_visitor);
    rt::ok!(ImplementationVisitor::visit_all_declarables(implementation_visitor));
    report_all_unused_macros();
    rt::ok!(ImplementationVisitor::generate_builtin_definitions_and_interface_descriptors(
        implementation_visitor,
        output_directory
    ));
    rt::ok!(ImplementationVisitor::generate_bit_fields(implementation_visitor, output_directory));
    rt::ok!(ImplementationVisitor::generate_class_definitions(implementation_visitor, output_directory));
    rt::ok!(ImplementationVisitor::generate_class_debug_readers(implementation_visitor, output_directory));
    ImplementationVisitor::generate_enum_verifiers(implementation_visitor, output_directory);
    rt::ok!(ImplementationVisitor::generate_exported_macros_assembler(implementation_visitor, output_directory));
    rt::ok!(ImplementationVisitor::generate_csa_types(implementation_visitor, output_directory));
    ImplementationVisitor::end_generated_files(implementation_visitor);
    ImplementationVisitor::end_debug_macros_file(implementation_visitor);
    rt::ok!(ImplementationVisitor::generate_implementation(implementation_visitor, output_directory));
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
    source: *const basic_string<i8>,
    options: *mut TorqueCompilerOptions,
) {
    rt::local!(compiler_options_scope, ContextualVariableScope<CurrentCompilerOptions, TorqueCompilerOptions>);
    ContextualVariableScope::<CurrentCompilerOptions, TorqueCompilerOptions>::construct_from_ref(
        compiler_options_scope,
        options,
    );
    let _compiler_options_scope = rt::guard(compiler_options_scope);
    rt::local!(target_architecture, ContextualVariableScope<TargetArchitecture, TargetArchitecture>);
    ContextualVariableScope::<TargetArchitecture, TargetArchitecture>::construct_from_bool(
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
    {
        rt::temp!(t, basic_string<i8>);
        ContextualVariableScope::<CurrentSourceFile, SourceId>::construct_6(
            no_file_scope,
            SourceFileMap::add_source({
                <basic_string<i8>>::construct_with_s(t.p(), c"dummy-filename.tq".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            }),
        );
    }
    let _no_file_scope = rt::guard(no_file_scope);
    rt::local!(ast_scope, ContextualVariableScope<CurrentAst, Ast>);
    ContextualVariableScope::<CurrentAst, Ast>::construct_3(ast_scope);
    let _ast_scope = rt::guard(ast_scope);
    rt::local!(messages_scope, ContextualVariableScope<TorqueMessages, VectorTorqueMessage>);
    ContextualVariableScope::<TorqueMessages, VectorTorqueMessage>::construct_4(messages_scope);
    let _messages_scope = rt::guard(messages_scope);
    rt::local!(server_data_scope, ContextualVariableScope<LanguageServerData, LanguageServerData>);
    ContextualVariableScope::<LanguageServerData, LanguageServerData>::construct_3(server_data_scope);
    let _server_data_scope = rt::guard(server_data_scope);
    TorqueCompilerResult::construct(ret);
    let _result = rt::guard(ret);
    'tried: {
        'caught: {
            rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
            rt::ok!(parse_torque(source), break 'caught);
            if !<basic_string<i8>>::empty(&raw const (*options).layout_json_path) && (*options).use_cpp_layouts {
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
    optional_2::<SourceFileMap, OptionalMoveBaseSourceFileMap>::assign_v_ref(
        &raw mut (*ret).source_file_map,
        ContextualVariable::<SourceFileMap, SourceFileMap>::get(),
    );
    LanguageServerData::assign_move(
        &raw mut (*ret).language_server_data,
        ContextualVariable::<LanguageServerData, LanguageServerData>::get(),
    );
    VectorTorqueMessage::assign_move_vector_move_2(
        &raw mut (*ret).messages,
        ContextualVariable::<TorqueMessages, VectorTorqueMessage>::get(),
    );
    core::mem::forget(_result);
}

pub unsafe fn compile_torque_vector(
    ret: *mut TorqueCompilerResult,
    files: *const VectorStringAllocator,
    options: *mut TorqueCompilerOptions,
) {
    rt::local!(compiler_options_scope, ContextualVariableScope<CurrentCompilerOptions, TorqueCompilerOptions>);
    ContextualVariableScope::<CurrentCompilerOptions, TorqueCompilerOptions>::construct_from_ref(
        compiler_options_scope,
        options,
    );
    let _compiler_options_scope = rt::guard(compiler_options_scope);
    rt::local!(target_architecture, ContextualVariableScope<TargetArchitecture, TargetArchitecture>);
    ContextualVariableScope::<TargetArchitecture, TargetArchitecture>::construct_from_bool(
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
    ContextualVariableScope::<CurrentSourceFile, SourceId>::construct_6(unknown_source_file_scope, SourceId::invalid());
    let _unknown_source_file_scope = rt::guard(unknown_source_file_scope);
    rt::local!(ast_scope, ContextualVariableScope<CurrentAst, Ast>);
    ContextualVariableScope::<CurrentAst, Ast>::construct_3(ast_scope);
    let _ast_scope = rt::guard(ast_scope);
    rt::local!(messages_scope, ContextualVariableScope<TorqueMessages, VectorTorqueMessage>);
    ContextualVariableScope::<TorqueMessages, VectorTorqueMessage>::construct_4(messages_scope);
    let _messages_scope = rt::guard(messages_scope);
    rt::local!(server_data_scope, ContextualVariableScope<LanguageServerData, LanguageServerData>);
    ContextualVariableScope::<LanguageServerData, LanguageServerData>::construct_3(server_data_scope);
    let _server_data_scope = rt::guard(server_data_scope);
    TorqueCompilerResult::construct(ret);
    let _result = rt::guard(ret);
    'tried: {
        'caught: {
            rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
            for path in
                rt::each(VectorStringAllocator::begin_const(files).__i, VectorStringAllocator::end_const(files).__i)
            {
                rt::ok!(read_and_parse_torque_file(path), break 'caught);
            }
            if !<basic_string<i8>>::empty(&raw const (*options).layout_json_path) && (*options).use_cpp_layouts {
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
    optional_2::<SourceFileMap, OptionalMoveBaseSourceFileMap>::assign_v_ref(
        &raw mut (*ret).source_file_map,
        ContextualVariable::<SourceFileMap, SourceFileMap>::get(),
    );
    LanguageServerData::assign_move(
        &raw mut (*ret).language_server_data,
        ContextualVariable::<LanguageServerData, LanguageServerData>::get(),
    );
    VectorTorqueMessage::assign_move_vector_move_2(
        &raw mut (*ret).messages,
        ContextualVariable::<TorqueMessages, VectorTorqueMessage>::get(),
    );
    core::mem::forget(_result);
}

pub unsafe fn compile_torque_for_kythe(
    ret: *mut TorqueCompilerResult,
    units: *mut VectorTorqueCompilationUnit,
    options: *mut TorqueCompilerOptions,
    consumer: *mut KytheConsumer,
) {
    rt::local!(compiler_options_scope, ContextualVariableScope<CurrentCompilerOptions, TorqueCompilerOptions>);
    ContextualVariableScope::<CurrentCompilerOptions, TorqueCompilerOptions>::construct_from_ref(
        compiler_options_scope,
        options,
    );
    let _compiler_options_scope = rt::guard(compiler_options_scope);
    rt::local!(target_architecture, ContextualVariableScope<TargetArchitecture, TargetArchitecture>);
    ContextualVariableScope::<TargetArchitecture, TargetArchitecture>::construct_from_bool(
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
    ContextualVariableScope::<CurrentSourceFile, SourceId>::construct_6(unknown_source_file_scope, SourceId::invalid());
    let _unknown_source_file_scope = rt::guard(unknown_source_file_scope);
    rt::local!(ast_scope, ContextualVariableScope<CurrentAst, Ast>);
    ContextualVariableScope::<CurrentAst, Ast>::construct_3(ast_scope);
    let _ast_scope = rt::guard(ast_scope);
    rt::local!(messages_scope, ContextualVariableScope<TorqueMessages, VectorTorqueMessage>);
    ContextualVariableScope::<TorqueMessages, VectorTorqueMessage>::construct_4(messages_scope);
    let _messages_scope = rt::guard(messages_scope);
    rt::local!(server_data_scope, ContextualVariableScope<LanguageServerData, LanguageServerData>);
    ContextualVariableScope::<LanguageServerData, LanguageServerData>::construct_3(server_data_scope);
    let _server_data_scope = rt::guard(server_data_scope);
    rt::local!(kythe_scope, ContextualVariableScope<KytheData, KytheData>);
    ContextualVariableScope::<KytheData, KytheData>::construct_3(kythe_scope);
    let _kythe_scope = rt::guard(kythe_scope);
    KytheData::set_consumer(consumer);
    TorqueCompilerResult::construct(ret);
    let _result = rt::guard(ret);
    'tried: {
        'caught: {
            rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
            for unit in
                rt::each(VectorTorqueCompilationUnit::begin(units).__i, VectorTorqueCompilationUnit::end(units).__i)
            {
                let source_id: SourceId = {
                    rt::temp!(t, basic_string<i8>);
                    SourceFileMap::add_source({
                        <basic_string<i8>>::construct_copy(t.p(), &raw const (*unit).source_file_path);
                        t.live()
                    })
                };
                rt::local!(source_id_scope, ContextualVariableScope<CurrentSourceFile, SourceId>);
                ContextualVariableScope::<CurrentSourceFile, SourceId>::construct_6(source_id_scope, source_id);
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
    optional_2::<SourceFileMap, OptionalMoveBaseSourceFileMap>::assign_v_ref(
        &raw mut (*ret).source_file_map,
        ContextualVariable::<SourceFileMap, SourceFileMap>::get(),
    );
    LanguageServerData::assign_move(
        &raw mut (*ret).language_server_data,
        ContextualVariable::<LanguageServerData, LanguageServerData>::get(),
    );
    VectorTorqueMessage::assign_move_vector_move_2(
        &raw mut (*ret).messages,
        ContextualVariable::<TorqueMessages, VectorTorqueMessage>::get(),
    );
    core::mem::forget(_result);
}
