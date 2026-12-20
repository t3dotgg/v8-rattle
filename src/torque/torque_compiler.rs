// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/torque-compiler.cc, src/torque/torque-compiler.h

use crate::lib::__iterator::istreambuf_iterator::istreambuf_iterator_i8;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_SourceFileMap_0, optional_string};
use crate::lib::__vector::vector::{vector_TorqueCompilationUnit, vector_TorqueMessage, vector_string};
use crate::lib::fstream::ifstream;
use crate::lib::ios::{ios, ios_base};
use crate::lib::istream::istream;
use crate::lib::string::basic_string;
use crate::src::base::contextual::{ContextualVariable, ContextualVariable_Scope};
use crate::src::base::logging::V8_Fatal;
use crate::src::torque::ast::{Ast, CurrentAst};
use crate::src::torque::declarable::{CurrentScope, Namespace, Scope};
use crate::src::torque::declaration_visitor::{DeclarationVisitor, PredeclarationVisitor};
use crate::src::torque::global_context::{GlobalContext, TargetArchitecture};
use crate::src::torque::implementation_visitor::{ImplementationVisitor, ReportAllUnusedMacros};
use crate::src::torque::kythe_data::{KytheConsumer, KytheData};
use crate::src::torque::layout_loader::{ImportCppLayouts, VerifyCppLayouts};
use crate::src::torque::rust_generator::RustBorder;
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::{CurrentSourceFile, SourceFileMap, SourceId};
use crate::src::torque::torque_parser::ParseTorque;
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::utils::{
    FileUriDecode, MessageBuilder, TorqueAbortCompilation, TorqueMessages,
    torque_Error_i8_array_ref_string_ref_80_9533b,
};

pub unsafe fn ReadFile(ret: *mut optional_string, path: *const basic_string<i8>) {
    rt::local!(file_stream, ifstream);
    ifstream::ctor_string_ref(file_stream, path, ios_base::in_);
    let _file_stream = rt::guard(file_stream);
    if !ios::good(rt::virtual_base_const::<ifstream, ios>(file_stream, -3)) {
        *ret = optional_string::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    {
        rt::temp!(t_1, basic_string<i8>);
        optional_string::__Cr_ctor_string_ref_389_f6363(ret, {
            <basic_string<i8>>::ctor_istreambuf_iterator_i8_0(
                t_1.p(),
                istreambuf_iterator_i8::new_istream_ref(file_stream as *mut istream),
                istreambuf_iterator_i8::new(),
                rt::zeroed!(allocator<i8>),
            );
            t_1.live()
        });
    }
}

pub unsafe fn ReadAndParseTorqueFile(path: *const basic_string<i8>) {
    let source_id: SourceId = {
        rt::temp!(t_1, basic_string<i8>);
        SourceFileMap::AddSource({
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), path);
            t_1.live()
        })
    };
    rt::local!(source_id_scope, ContextualVariable_Scope<CurrentSourceFile, SourceId>);
    ContextualVariable_Scope::<CurrentSourceFile, SourceId>::ctor_SourceId_ref(source_id_scope, source_id);
    let _source_id_scope = rt::guard(source_id_scope);
    // path might be either a normal file path or an encoded URI.
    rt::local!(maybe_content, optional_string);
    {
        rt::temp!(t_2, basic_string<i8>);
        ReadFile(maybe_content, {
            SourceFileMap::AbsolutePath(t_2.p(), source_id);
            t_2.live()
        });
    }
    let _maybe_content = rt::guard(maybe_content);
    if !optional_string::__Cr_to_bool_const_a5a8d(maybe_content) {
        {
            rt::local!(maybe_path, optional_string);
            FileUriDecode(maybe_path, <basic_string<i8>>::to_string_view(path));
            let _maybe_path = rt::guard(maybe_path);
            if optional_string::__Cr_to_bool_const_a5a8d(maybe_path) {
                {
                    rt::temp!(t_3, optional_string);
                    optional_string::__Cr_op_assign_optional_string_ref_dc68f(maybe_content, {
                        ReadFile(t_3.p(), optional_string::__Cr_op_deref_6c06b(maybe_path));
                        t_3.live()
                    });
                }
            }
        }
    }
    if !optional_string::__Cr_to_bool_const_a5a8d(maybe_content) {
        {
            rt::temp!(t_4, MessageBuilder);
            {
                MessageBuilder::Throw({
                    torque_Error_i8_array_ref_string_ref_80_9533b::<28>(
                        t_4.p(),
                        c"Cannot open file path/uri: ".as_ptr() as *const [i8; 28],
                        path,
                    );
                    t_4.live()
                });
                return rt::nothing();
            }
        }
    }
    rt::ok!(ParseTorque(optional_string::__Cr_op_deref_6c06b(maybe_content)));
}

pub unsafe fn CompileCurrentAst(options: *mut TorqueCompilerOptions) {
    rt::local!(output_directory, basic_string<i8>);
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(output_directory, &raw const (*options).output_directory);
    let _output_directory = rt::guard(output_directory);
    rt::local!(global_context, ContextualVariable_Scope<GlobalContext, GlobalContext>);
    ContextualVariable_Scope::<GlobalContext, GlobalContext>::ctor_Ast(
        global_context,
        ContextualVariable::<CurrentAst, Ast>::base_Get_55196(),
    );
    let _global_context = rt::guard(global_context);
    if (*options).collect_language_server_data {
        GlobalContext::SetCollectLanguageServerData();
    }
    if (*options).collect_kythe_data {
        GlobalContext::SetCollectKytheData();
    }
    if (*options).force_assert_statements {
        GlobalContext::SetForceAssertStatements();
    }
    if (*options).annotate_ir {
        GlobalContext::SetAnnotateIR();
    }
    if (*options).output_rust {
        GlobalContext::SetOutputRust();
    }
    if (*options).torque_dwarf {
        GlobalContext::SetTorqueDwarf();
    }
    if (*options).kythe_inline_metadata {
        GlobalContext::SetKytheInlineMetadata();
    }
    if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*options).kythe_default_corpus) {
        {
            rt::temp!(t_1, basic_string<i8>);
            GlobalContext::SetKytheDefaultCorpus({
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const (*options).kythe_default_corpus);
                t_1.live()
            });
        }
    }
    rt::local!(type_oracle, ContextualVariable_Scope<TypeOracle, TypeOracle>);
    ContextualVariable_Scope::<TypeOracle, TypeOracle>::base_ctor_39_00433(type_oracle);
    let _type_oracle = rt::guard(type_oracle);
    rt::local!(current_namespace, ContextualVariable_Scope<CurrentScope, *mut Scope>);
    ContextualVariable_Scope::<CurrentScope, *mut Scope>::base_ctor_T_39_a03a3::<Namespace>(
        current_namespace,
        GlobalContext::GetDefaultNamespace(),
    );
    let _current_namespace = rt::guard(current_namespace);
    // Two-step process of predeclaration + resolution allows to resolve type
    // declarations independent of the order they are given.
    rt::ok!(PredeclarationVisitor::Predeclare(GlobalContext::ast()));
    rt::ok!(PredeclarationVisitor::ResolvePredeclarations());
    // Process other declarations.
    rt::ok!(DeclarationVisitor::Visit(GlobalContext::ast()));
    // A class types' fields are resolved here, which allows two class fields to
    // mutually refer to each others.
    rt::ok!(TypeOracle::FinalizeAggregateTypes());
    // With all class layouts finalized, cross-check them against the C++
    // layouts in the metagen layout JSON.
    if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*options).layout_json_path) {
        rt::ok!(VerifyCppLayouts(&raw const (*options).layout_json_path));
    }
    if (*options).output_tsa {
        rt::fatal!(V8_Fatal, c"unreachable code");
    }
    rt::local!(implementation_visitor, ImplementationVisitor);
    ImplementationVisitor::ctor(implementation_visitor);
    let _implementation_visitor = rt::guard(implementation_visitor);
    ImplementationVisitor::SetDryRun(
        implementation_visitor,
        <basic_string<i8>>::__Cr_empty_const_672c8(output_directory),
    );
    rt::ok!(ImplementationVisitor::GenerateInstanceTypes(implementation_visitor, output_directory));
    if (*options).output_rust {
        rt::local!(rust_border, ContextualVariable_Scope<RustBorder, RustBorder>);
        ContextualVariable_Scope::<RustBorder, RustBorder>::base_ctor_39_a8353(rust_border);
        let _rust_border = rt::guard(rust_border);
        rt::ok!(ImplementationVisitor::VisitAllDeclarables(implementation_visitor));
        ReportAllUnusedMacros();
        rt::ok!(ImplementationVisitor::GenerateRust(implementation_visitor, output_directory));
        return;
    }
    rt::ok!(ImplementationVisitor::BeginGeneratedFiles(implementation_visitor));
    ImplementationVisitor::BeginDebugMacrosFile(implementation_visitor);
    rt::ok!(ImplementationVisitor::VisitAllDeclarables(implementation_visitor));
    ReportAllUnusedMacros();
    rt::ok!(ImplementationVisitor::GenerateBuiltinDefinitionsAndInterfaceDescriptors(
        implementation_visitor,
        output_directory
    ));
    rt::ok!(ImplementationVisitor::GenerateBitFields(implementation_visitor, output_directory));
    rt::ok!(ImplementationVisitor::GenerateClassDefinitions(implementation_visitor, output_directory));
    rt::ok!(ImplementationVisitor::GenerateClassDebugReaders(implementation_visitor, output_directory));
    ImplementationVisitor::GenerateEnumVerifiers(implementation_visitor, output_directory);
    rt::ok!(ImplementationVisitor::GenerateExportedMacrosAssembler(implementation_visitor, output_directory));
    rt::ok!(ImplementationVisitor::GenerateCSATypes(implementation_visitor, output_directory));
    ImplementationVisitor::EndGeneratedFiles(implementation_visitor);
    ImplementationVisitor::EndDebugMacrosFile(implementation_visitor);
    rt::ok!(ImplementationVisitor::GenerateImplementation(implementation_visitor, output_directory));
    if GlobalContext::collect_language_server_data() {
        {
            rt::temp!(t_2, GlobalContext);
            LanguageServerData::SetGlobalContext({
                GlobalContext::ctor_GlobalContext_ref(
                    t_2.p(),
                    ContextualVariable::<GlobalContext, GlobalContext>::base_Get_43097(),
                );
                t_2.live()
            });
        }
        {
            rt::temp!(t_3, TypeOracle);
            LanguageServerData::SetTypeOracle({
                TypeOracle::ctor_TypeOracle_ref(
                    t_3.p(),
                    ContextualVariable::<TypeOracle, TypeOracle>::base_Get_236ad(),
                );
                t_3.live()
            });
        }
    }
}

pub unsafe fn CompileTorque(
    ret: *mut TorqueCompilerResult,
    source: *const basic_string<i8>,
    options: *mut TorqueCompilerOptions,
) {
    rt::local!(compiler_options_scope, ContextualVariable_Scope<CurrentCompilerOptions, TorqueCompilerOptions>);
    ContextualVariable_Scope::<CurrentCompilerOptions, TorqueCompilerOptions>::ctor_TorqueCompilerOptions_ref(
        compiler_options_scope,
        options,
    );
    let _compiler_options_scope = rt::guard(compiler_options_scope);
    rt::local!(target_architecture, ContextualVariable_Scope<TargetArchitecture, TargetArchitecture>);
    ContextualVariable_Scope::<TargetArchitecture, TargetArchitecture>::ctor_bool_ref(
        target_architecture,
        (*options).force_32bit_output,
    );
    let _target_architecture = rt::guard(target_architecture);
    rt::local!(source_map_scope, ContextualVariable_Scope<SourceFileMap, SourceFileMap>);
    ContextualVariable_Scope::<SourceFileMap, SourceFileMap>::ctor_string_ref(
        source_map_scope,
        &raw mut (*options).v8_root,
    );
    let _source_map_scope = rt::guard(source_map_scope);
    rt::local!(no_file_scope, ContextualVariable_Scope<CurrentSourceFile, SourceId>);
    {
        rt::temp!(t_1, basic_string<i8>);
        ContextualVariable_Scope::<CurrentSourceFile, SourceId>::ctor_SourceId_ref(
            no_file_scope,
            SourceFileMap::AddSource({
                <basic_string<i8>>::ctor_0(t_1.p(), c"dummy-filename.tq".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }),
        );
    }
    let _no_file_scope = rt::guard(no_file_scope);
    rt::local!(ast_scope, ContextualVariable_Scope<CurrentAst, Ast>);
    ContextualVariable_Scope::<CurrentAst, Ast>::base_ctor_39_72c5d(ast_scope);
    let _ast_scope = rt::guard(ast_scope);
    rt::local!(messages_scope, ContextualVariable_Scope<TorqueMessages, vector_TorqueMessage>);
    ContextualVariable_Scope::<TorqueMessages, vector_TorqueMessage>::base_ctor_39_7a2ca(messages_scope);
    let _messages_scope = rt::guard(messages_scope);
    rt::local!(server_data_scope, ContextualVariable_Scope<LanguageServerData, LanguageServerData>);
    ContextualVariable_Scope::<LanguageServerData, LanguageServerData>::base_ctor_39_f6370(server_data_scope);
    let _server_data_scope = rt::guard(server_data_scope);
    TorqueCompilerResult::ctor(ret);
    let _result = rt::guard(ret);
    'tried: {
        'caught: {
            rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
            rt::ok!(ParseTorque(source), break 'caught);
            if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*options).layout_json_path)
                && (*options).use_cpp_layouts
            {
                rt::ok!(
                    ImportCppLayouts(
                        &raw const (*options).layout_json_path,
                        &raw const (*options).layout_positions_path
                    ),
                    break 'caught
                );
            }
            {
                rt::temp!(t_2, TorqueCompilerOptions);
                rt::ok!(
                    CompileCurrentAst({
                        TorqueCompilerOptions::ctor_TorqueCompilerOptions_ref(t_2.p(), options);
                        t_2.live()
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
    __Cr_optional_695cf::<SourceFileMap, __optional_move_base_SourceFileMap_0>::__Cr_op_assign_SourceFileMap_ref_0_SourceFileMap_ref_444_700c8(&raw mut (*ret).source_file_map, ContextualVariable::<SourceFileMap, SourceFileMap>::base_Get_644c8());
    LanguageServerData::op_assign(
        &raw mut (*ret).language_server_data,
        ContextualVariable::<LanguageServerData, LanguageServerData>::base_Get_189dd(),
    );
    vector_TorqueMessage::__Cr_op_assign_vector_TorqueMessage_ref_f7a7f(
        &raw mut (*ret).messages,
        ContextualVariable::<TorqueMessages, vector_TorqueMessage>::base_Get_fa0e3(),
    );
    core::mem::forget(_result);
}

pub unsafe fn CompileTorque_vector_string_ref(
    ret: *mut TorqueCompilerResult,
    files: *const vector_string,
    options: *mut TorqueCompilerOptions,
) {
    rt::local!(compiler_options_scope, ContextualVariable_Scope<CurrentCompilerOptions, TorqueCompilerOptions>);
    ContextualVariable_Scope::<CurrentCompilerOptions, TorqueCompilerOptions>::ctor_TorqueCompilerOptions_ref(
        compiler_options_scope,
        options,
    );
    let _compiler_options_scope = rt::guard(compiler_options_scope);
    rt::local!(target_architecture, ContextualVariable_Scope<TargetArchitecture, TargetArchitecture>);
    ContextualVariable_Scope::<TargetArchitecture, TargetArchitecture>::ctor_bool_ref(
        target_architecture,
        (*options).force_32bit_output,
    );
    let _target_architecture = rt::guard(target_architecture);
    rt::local!(source_map_scope, ContextualVariable_Scope<SourceFileMap, SourceFileMap>);
    ContextualVariable_Scope::<SourceFileMap, SourceFileMap>::ctor_string_ref(
        source_map_scope,
        &raw mut (*options).v8_root,
    );
    let _source_map_scope = rt::guard(source_map_scope);
    rt::local!(unknown_source_file_scope, ContextualVariable_Scope<CurrentSourceFile, SourceId>);
    ContextualVariable_Scope::<CurrentSourceFile, SourceId>::ctor_SourceId_ref(
        unknown_source_file_scope,
        SourceId::Invalid(),
    );
    let _unknown_source_file_scope = rt::guard(unknown_source_file_scope);
    rt::local!(ast_scope, ContextualVariable_Scope<CurrentAst, Ast>);
    ContextualVariable_Scope::<CurrentAst, Ast>::base_ctor_39_72c5d(ast_scope);
    let _ast_scope = rt::guard(ast_scope);
    rt::local!(messages_scope, ContextualVariable_Scope<TorqueMessages, vector_TorqueMessage>);
    ContextualVariable_Scope::<TorqueMessages, vector_TorqueMessage>::base_ctor_39_7a2ca(messages_scope);
    let _messages_scope = rt::guard(messages_scope);
    rt::local!(server_data_scope, ContextualVariable_Scope<LanguageServerData, LanguageServerData>);
    ContextualVariable_Scope::<LanguageServerData, LanguageServerData>::base_ctor_39_f6370(server_data_scope);
    let _server_data_scope = rt::guard(server_data_scope);
    TorqueCompilerResult::ctor(ret);
    let _result = rt::guard(ret);
    'tried: {
        'caught: {
            rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
            for path in rt::each(vector_string::begin_const(files).__i_, vector_string::end_const(files).__i_) {
                rt::ok!(ReadAndParseTorqueFile(path), break 'caught);
            }
            if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*options).layout_json_path)
                && (*options).use_cpp_layouts
            {
                rt::ok!(
                    ImportCppLayouts(
                        &raw const (*options).layout_json_path,
                        &raw const (*options).layout_positions_path
                    ),
                    break 'caught
                );
            }
            {
                rt::temp!(t_1, TorqueCompilerOptions);
                rt::ok!(
                    CompileCurrentAst({
                        TorqueCompilerOptions::ctor_TorqueCompilerOptions_ref(t_1.p(), options);
                        t_1.live()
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
    __Cr_optional_695cf::<SourceFileMap, __optional_move_base_SourceFileMap_0>::__Cr_op_assign_SourceFileMap_ref_0_SourceFileMap_ref_444_700c8(&raw mut (*ret).source_file_map, ContextualVariable::<SourceFileMap, SourceFileMap>::base_Get_644c8());
    LanguageServerData::op_assign(
        &raw mut (*ret).language_server_data,
        ContextualVariable::<LanguageServerData, LanguageServerData>::base_Get_189dd(),
    );
    vector_TorqueMessage::__Cr_op_assign_vector_TorqueMessage_ref_f7a7f(
        &raw mut (*ret).messages,
        ContextualVariable::<TorqueMessages, vector_TorqueMessage>::base_Get_fa0e3(),
    );
    core::mem::forget(_result);
}

pub unsafe fn CompileTorqueForKythe(
    ret: *mut TorqueCompilerResult,
    units: *mut vector_TorqueCompilationUnit,
    options: *mut TorqueCompilerOptions,
    consumer: *mut KytheConsumer,
) {
    rt::local!(compiler_options_scope, ContextualVariable_Scope<CurrentCompilerOptions, TorqueCompilerOptions>);
    ContextualVariable_Scope::<CurrentCompilerOptions, TorqueCompilerOptions>::ctor_TorqueCompilerOptions_ref(
        compiler_options_scope,
        options,
    );
    let _compiler_options_scope = rt::guard(compiler_options_scope);
    rt::local!(target_architecture, ContextualVariable_Scope<TargetArchitecture, TargetArchitecture>);
    ContextualVariable_Scope::<TargetArchitecture, TargetArchitecture>::ctor_bool_ref(
        target_architecture,
        (*options).force_32bit_output,
    );
    let _target_architecture = rt::guard(target_architecture);
    rt::local!(source_map_scope, ContextualVariable_Scope<SourceFileMap, SourceFileMap>);
    ContextualVariable_Scope::<SourceFileMap, SourceFileMap>::ctor_string_ref(
        source_map_scope,
        &raw mut (*options).v8_root,
    );
    let _source_map_scope = rt::guard(source_map_scope);
    rt::local!(unknown_source_file_scope, ContextualVariable_Scope<CurrentSourceFile, SourceId>);
    ContextualVariable_Scope::<CurrentSourceFile, SourceId>::ctor_SourceId_ref(
        unknown_source_file_scope,
        SourceId::Invalid(),
    );
    let _unknown_source_file_scope = rt::guard(unknown_source_file_scope);
    rt::local!(ast_scope, ContextualVariable_Scope<CurrentAst, Ast>);
    ContextualVariable_Scope::<CurrentAst, Ast>::base_ctor_39_72c5d(ast_scope);
    let _ast_scope = rt::guard(ast_scope);
    rt::local!(messages_scope, ContextualVariable_Scope<TorqueMessages, vector_TorqueMessage>);
    ContextualVariable_Scope::<TorqueMessages, vector_TorqueMessage>::base_ctor_39_7a2ca(messages_scope);
    let _messages_scope = rt::guard(messages_scope);
    rt::local!(server_data_scope, ContextualVariable_Scope<LanguageServerData, LanguageServerData>);
    ContextualVariable_Scope::<LanguageServerData, LanguageServerData>::base_ctor_39_f6370(server_data_scope);
    let _server_data_scope = rt::guard(server_data_scope);
    rt::local!(kythe_scope, ContextualVariable_Scope<KytheData, KytheData>);
    ContextualVariable_Scope::<KytheData, KytheData>::base_ctor_39_aa02d(kythe_scope);
    let _kythe_scope = rt::guard(kythe_scope);
    KytheData::SetConsumer(consumer);
    TorqueCompilerResult::ctor(ret);
    let _result = rt::guard(ret);
    'tried: {
        'caught: {
            rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
            for unit in
                rt::each(vector_TorqueCompilationUnit::begin(units).__i_, vector_TorqueCompilationUnit::end(units).__i_)
            {
                let source_id: SourceId = {
                    rt::temp!(t_1, basic_string<i8>);
                    SourceFileMap::AddSource({
                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const (*unit).source_file_path);
                        t_1.live()
                    })
                };
                rt::local!(source_id_scope, ContextualVariable_Scope<CurrentSourceFile, SourceId>);
                ContextualVariable_Scope::<CurrentSourceFile, SourceId>::ctor_SourceId_ref(source_id_scope, source_id);
                let _source_id_scope = rt::guard(source_id_scope);
                rt::ok!(ParseTorque(&raw const (*unit).file_content), break 'caught);
            }
            {
                rt::temp!(t_2, TorqueCompilerOptions);
                rt::ok!(
                    CompileCurrentAst({
                        TorqueCompilerOptions::ctor_TorqueCompilerOptions_ref(t_2.p(), options);
                        t_2.live()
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
    __Cr_optional_695cf::<SourceFileMap, __optional_move_base_SourceFileMap_0>::__Cr_op_assign_SourceFileMap_ref_0_SourceFileMap_ref_444_700c8(&raw mut (*ret).source_file_map, ContextualVariable::<SourceFileMap, SourceFileMap>::base_Get_644c8());
    LanguageServerData::op_assign(
        &raw mut (*ret).language_server_data,
        ContextualVariable::<LanguageServerData, LanguageServerData>::base_Get_189dd(),
    );
    vector_TorqueMessage::__Cr_op_assign_vector_TorqueMessage_ref_f7a7f(
        &raw mut (*ret).messages,
        ContextualVariable::<TorqueMessages, vector_TorqueMessage>::base_Get_fa0e3(),
    );
    core::mem::forget(_result);
}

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

impl rt::Destroy for TorqueCompilerOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueCompilerOptions) { TorqueCompilerOptions::dtor(this) }
}

impl TorqueCompilerOptions {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        <basic_string<i8>>::ctor_0(&raw mut (*this).output_directory, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));

        <basic_string<i8>>::ctor_0(&raw mut (*this).v8_root, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));

        (*this).collect_language_server_data = false;
        (*this).collect_kythe_data = false;
        (*this).output_tsa = false;
        (*this).output_rust = false;
        (*this).force_assert_statements = false;
        (*this).force_32bit_output = false;
        (*this).annotate_ir = false;
        (*this).strip_v8_root = false;
        (*this).torque_dwarf = false;
        <basic_string<i8>>::ctor_0(&raw mut (*this).layout_json_path, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));

        (*this).use_cpp_layouts = false;
        <basic_string<i8>>::ctor_0(
            &raw mut (*this).layout_positions_path,
            rt::EMPTY.as_ptr(),
            rt::zeroed!(allocator<i8>),
        );

        (*this).kythe_inline_metadata = false;
        <basic_string<i8>>::ctor_0(
            &raw mut (*this).kythe_default_corpus,
            rt::EMPTY.as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
    }

    #[inline]
    pub unsafe fn ctor_TorqueCompilerOptions_ref(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).output_directory,
            &raw const (*p1).output_directory,
        );

        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).v8_root, &raw const (*p1).v8_root);

        (*this).collect_language_server_data = (*p1).collect_language_server_data;
        (*this).collect_kythe_data = (*p1).collect_kythe_data;
        (*this).output_tsa = (*p1).output_tsa;
        (*this).output_rust = (*p1).output_rust;
        (*this).force_assert_statements = (*p1).force_assert_statements;
        (*this).force_32bit_output = (*p1).force_32bit_output;
        (*this).annotate_ir = (*p1).annotate_ir;
        (*this).strip_v8_root = (*p1).strip_v8_root;
        (*this).torque_dwarf = (*p1).torque_dwarf;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).layout_json_path,
            &raw const (*p1).layout_json_path,
        );

        (*this).use_cpp_layouts = (*p1).use_cpp_layouts;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).layout_positions_path,
            &raw const (*p1).layout_positions_path,
        );

        (*this).kythe_inline_metadata = (*p1).kythe_inline_metadata;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).kythe_default_corpus,
            &raw const (*p1).kythe_default_corpus,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).kythe_default_corpus);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).layout_positions_path);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).layout_json_path);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).v8_root);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).output_directory);
    }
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
    pub source_file_map: __Cr_optional_695cf<SourceFileMap, __optional_move_base_SourceFileMap_0>,
    /// Eagerly collected data needed for the LanguageServer.
    /// Set the corresponding options flag to enable.
    pub language_server_data: LanguageServerData,
    /// Errors collected during compilation.
    pub messages: vector_TorqueMessage,
}

impl rt::Destroy for TorqueCompilerResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueCompilerResult) { TorqueCompilerResult::dtor(this) }
}

impl TorqueCompilerResult {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).source_file_map =
            __Cr_optional_695cf::<SourceFileMap, __optional_move_base_SourceFileMap_0>::__Cr_new_5e35f();
        LanguageServerData::ctor(&raw mut (*this).language_server_data);
        (*this).messages = vector_TorqueMessage::new();
    }

    #[inline]
    pub unsafe fn ctor_TorqueCompilerResult_ref(this: *mut Self, p1: *mut Self) {
        __Cr_optional_695cf::<SourceFileMap, __optional_move_base_SourceFileMap_0>::ctor_optional_SourceFileMap_ref(
            &raw mut (*this).source_file_map,
            &raw mut (*p1).source_file_map,
        );
        LanguageServerData::ctor_LanguageServerData_ref(
            &raw mut (*this).language_server_data,
            &raw mut (*p1).language_server_data,
        );
        (*this).messages = vector_TorqueMessage::__Cr_new_T_8c437(&raw mut (*p1).messages);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_TorqueMessage::__Cr_dtor_1d9fc(&raw mut (*this).messages);
        LanguageServerData::dtor(&raw mut (*this).language_server_data);
        __Cr_optional_695cf::<SourceFileMap, __optional_move_base_SourceFileMap_0>::__Cr_dtor_b5afc(
            &raw mut (*this).source_file_map,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueCompilationUnit {
    pub source_file_path: basic_string<i8>,
    pub file_content: basic_string<i8>,
}
