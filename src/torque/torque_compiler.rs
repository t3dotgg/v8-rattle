// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/torque-compiler.cc, src/torque/torque-compiler.h

use crate::lib::__iterator::istreambuf_iterator::istreambuf_iterator_i8;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_string;
use crate::lib::__vector::vector::vector_string;
use crate::lib::fstream::ifstream;
use crate::lib::ios::{ios, ios_base};
use crate::lib::istream::istream;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::torque::copies::lib::__optional::optional::optional_SourceFileMap;
use crate::src::torque::copies::lib::__vector::vector::{vector_TorqueCompilationUnit, vector_TorqueMessage};
use crate::src::torque::copies::src::base::contextual::{
    ContextualVariable_6eec_Scope, ContextualVariable_CurrentAst_Ast, ContextualVariable_CurrentAst_Ast_Scope,
    ContextualVariable_CurrentScope_Scope_ptr_Scope, ContextualVariable_CurrentSourceFile_SourceId_Scope,
    ContextualVariable_GlobalContext_GlobalContext, ContextualVariable_GlobalContext_GlobalContext_Scope,
    ContextualVariable_KytheData_KytheData_Scope, ContextualVariable_RustBorder_RustBorder_Scope,
    ContextualVariable_SourceFileMap_SourceFileMap, ContextualVariable_SourceFileMap_SourceFileMap_Scope,
    ContextualVariable_TorqueMessages_aba8, ContextualVariable_TorqueMessages_aba8_Scope,
    ContextualVariable_TypeOracle_TypeOracle, ContextualVariable_TypeOracle_TypeOracle_Scope, ContextualVariable_e067,
    ContextualVariable_e067_Scope, ContextualVariable_f770_Scope,
};
use crate::src::torque::declaration_visitor::{DeclarationVisitor, PredeclarationVisitor};
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::implementation_visitor::{ImplementationVisitor, ReportAllUnusedMacros};
use crate::src::torque::kythe_data::{KytheConsumer, KytheData};
use crate::src::torque::layout_loader::{ImportCppLayouts, VerifyCppLayouts};
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::{SourceFileMap, SourceId};
use crate::src::torque::torque_parser::ParseTorque;
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::utils::{
    FileUriDecode, MessageBuilder, TorqueAbortCompilation,
    torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_53ad9,
};

pub unsafe fn ReadFile(ret: *mut optional_string, path: *const string) {
    rt::large!(file_stream, ifstream);
    ifstream::ctor_string_ref(file_stream, path, ios_base::in_);
    let _file_stream = rt::guard(file_stream);
    if !ios::good(rt::virtual_base_const::<ifstream, ios>(file_stream, -3)) {
        *ret = optional_string::__Cr_new_nullopt_t_8e6df(nullopt);
        return;
    }
    {
        rt::temp!(t_1, string);
        optional_string::__Cr_ctor_string_0_string_ref_389_3ce25(ret, {
            string::ctor_istreambuf_iterator_i8_0(
                t_1.p(),
                istreambuf_iterator_i8::__Cr_new_istream_ref_b0d17(file_stream as *mut istream),
                istreambuf_iterator_i8::__Cr_new_c0876(),
                rt::zeroed!(allocator_i8),
            );
            t_1.live()
        });
    }
}

pub unsafe fn ReadAndParseTorqueFile(path: *const string) {
    let source_id: SourceId = {
        rt::temp!(t_1, string);
        SourceFileMap::AddSource({
            string::__Cr_ctor_string_ref_366d5(t_1.p(), path);
            t_1.live()
        })
    };
    let mut source_id_scope = rt::room!(ContextualVariable_CurrentSourceFile_SourceId_Scope);
    ContextualVariable_CurrentSourceFile_SourceId_Scope::ctor_SourceId_ref(&raw mut source_id_scope, source_id);
    let _source_id_scope = rt::guard(&raw mut source_id_scope);
    // path might be either a normal file path or an encoded URI.
    let mut maybe_content = rt::room!(optional_string);
    {
        rt::temp!(t_2, string);
        ReadFile(&raw mut maybe_content, {
            SourceFileMap::AbsolutePath(t_2.p(), source_id);
            t_2.live()
        });
    }
    let _maybe_content = rt::guard(&raw mut maybe_content);
    if !optional_string::__Cr_to_bool_const_cd2ea(&raw const maybe_content) {
        {
            let mut maybe_path = rt::room!(optional_string);
            FileUriDecode(&raw mut maybe_path, string::to_string_view(path));
            let _maybe_path = rt::guard(&raw mut maybe_path);
            if optional_string::__Cr_to_bool_const_cd2ea(&raw const maybe_path) {
                {
                    rt::temp!(t_3, optional_string);
                    optional_string::__Cr_op_assign_optional_string_ref_dc68f(&raw mut maybe_content, {
                        ReadFile(t_3.p(), optional_string::__Cr_op_deref_83742(&raw mut maybe_path));
                        t_3.live()
                    })
                };
            }
        }
    }
    if !optional_string::__Cr_to_bool_const_cd2ea(&raw const maybe_content) {
        {
            rt::temp!(t_4, MessageBuilder);
            {
                MessageBuilder::Throw({
                    torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_53ad9(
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
    rt::ok!(ParseTorque(optional_string::__Cr_op_deref_83742(&raw mut maybe_content)));
}

pub unsafe fn CompileCurrentAst(options: *mut TorqueCompilerOptions) {
    let mut output_directory = rt::room!(string);
    string::__Cr_ctor_string_ref_366d5(&raw mut output_directory, &raw const (*options).output_directory);
    let _output_directory = rt::guard(&raw mut output_directory);
    rt::large!(global_context, ContextualVariable_GlobalContext_GlobalContext_Scope);
    ContextualVariable_GlobalContext_GlobalContext_Scope::ctor_Ast(
        global_context,
        ContextualVariable_CurrentAst_Ast::Get(),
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
    if !string::empty(&raw const (*options).kythe_default_corpus) {
        {
            rt::temp!(t_1, string);
            GlobalContext::SetKytheDefaultCorpus({
                string::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const (*options).kythe_default_corpus);
                t_1.live()
            });
        }
    }
    rt::large!(type_oracle, ContextualVariable_TypeOracle_TypeOracle_Scope);
    ContextualVariable_TypeOracle_TypeOracle_Scope::ctor(type_oracle);
    let _type_oracle = rt::guard(type_oracle);
    let mut current_namespace = rt::room!(ContextualVariable_CurrentScope_Scope_ptr_Scope);
    ContextualVariable_CurrentScope_Scope_ptr_Scope::ctor_Namespace_ptr(
        &raw mut current_namespace,
        GlobalContext::GetDefaultNamespace(),
    );
    let _current_namespace = rt::guard(&raw mut current_namespace);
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
    if !string::empty(&raw const (*options).layout_json_path) {
        rt::ok!(VerifyCppLayouts(&raw const (*options).layout_json_path));
    }
    if (*options).output_tsa {
        rt::fatal!(V8_Fatal, c"unreachable code");
    }
    rt::large!(implementation_visitor, ImplementationVisitor);
    ImplementationVisitor::ctor(implementation_visitor);
    let _implementation_visitor = rt::guard(implementation_visitor);
    ImplementationVisitor::SetDryRun(implementation_visitor, string::empty(&raw const output_directory));
    rt::ok!(ImplementationVisitor::GenerateInstanceTypes(implementation_visitor, &raw const output_directory));
    if (*options).output_rust {
        let mut rust_border = rt::room!(ContextualVariable_RustBorder_RustBorder_Scope);
        ContextualVariable_RustBorder_RustBorder_Scope::ctor(&raw mut rust_border);
        let _rust_border = rt::guard(&raw mut rust_border);
        rt::ok!(ImplementationVisitor::VisitAllDeclarables(implementation_visitor));
        ReportAllUnusedMacros();
        rt::ok!(ImplementationVisitor::GenerateRust(implementation_visitor, &raw const output_directory));
        return;
    }
    rt::ok!(ImplementationVisitor::BeginGeneratedFiles(implementation_visitor));
    ImplementationVisitor::BeginDebugMacrosFile(implementation_visitor);
    rt::ok!(ImplementationVisitor::VisitAllDeclarables(implementation_visitor));
    ReportAllUnusedMacros();
    rt::ok!(ImplementationVisitor::GenerateBuiltinDefinitionsAndInterfaceDescriptors(
        implementation_visitor,
        &raw const output_directory
    ));
    rt::ok!(ImplementationVisitor::GenerateBitFields(implementation_visitor, &raw const output_directory));
    rt::ok!(ImplementationVisitor::GenerateClassDefinitions(implementation_visitor, &raw const output_directory));
    rt::ok!(ImplementationVisitor::GenerateClassDebugReaders(implementation_visitor, &raw const output_directory));
    ImplementationVisitor::GenerateEnumVerifiers(implementation_visitor, &raw const output_directory);
    rt::ok!(ImplementationVisitor::GenerateExportedMacrosAssembler(
        implementation_visitor,
        &raw const output_directory
    ));
    rt::ok!(ImplementationVisitor::GenerateCSATypes(implementation_visitor, &raw const output_directory));
    ImplementationVisitor::EndGeneratedFiles(implementation_visitor);
    ImplementationVisitor::EndDebugMacrosFile(implementation_visitor);
    rt::ok!(ImplementationVisitor::GenerateImplementation(implementation_visitor, &raw const output_directory));
    if GlobalContext::collect_language_server_data() {
        {
            rt::large_temp!(t_2, GlobalContext);
            LanguageServerData::SetGlobalContext({
                GlobalContext::ctor_GlobalContext_ref(t_2.p(), ContextualVariable_GlobalContext_GlobalContext::Get());
                t_2.live()
            });
        }
        {
            rt::large_temp!(t_3, TypeOracle);
            LanguageServerData::SetTypeOracle({
                TypeOracle::ctor_TypeOracle_ref(t_3.p(), ContextualVariable_TypeOracle_TypeOracle::Get());
                t_3.live()
            });
        }
    }
}

pub unsafe fn CompileTorque(
    ret: *mut TorqueCompilerResult,
    source: *const string,
    options: *mut TorqueCompilerOptions,
) {
    rt::large!(compiler_options_scope, ContextualVariable_f770_Scope);
    ContextualVariable_f770_Scope::ctor_TorqueCompilerOptions_ref(compiler_options_scope, options);
    let _compiler_options_scope = rt::guard(compiler_options_scope);
    let mut target_architecture = rt::room!(ContextualVariable_6eec_Scope);
    ContextualVariable_6eec_Scope::ctor_bool_ref(&raw mut target_architecture, (*options).force_32bit_output);
    let _target_architecture = rt::guard(&raw mut target_architecture);
    let mut source_map_scope = rt::room!(ContextualVariable_SourceFileMap_SourceFileMap_Scope);
    ContextualVariable_SourceFileMap_SourceFileMap_Scope::ctor_string_ref(
        &raw mut source_map_scope,
        &raw mut (*options).v8_root,
    );
    let _source_map_scope = rt::guard(&raw mut source_map_scope);
    let mut no_file_scope = rt::room!(ContextualVariable_CurrentSourceFile_SourceId_Scope);
    {
        rt::temp!(t_1, string);
        ContextualVariable_CurrentSourceFile_SourceId_Scope::ctor_SourceId(
            &raw mut no_file_scope,
            SourceFileMap::AddSource({
                string::ctor_0(t_1.p(), c"dummy-filename.tq".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            }),
        );
    }
    let _no_file_scope = rt::guard(&raw mut no_file_scope);
    let mut ast_scope = rt::room!(ContextualVariable_CurrentAst_Ast_Scope);
    ContextualVariable_CurrentAst_Ast_Scope::ctor(&raw mut ast_scope);
    let _ast_scope = rt::guard(&raw mut ast_scope);
    let mut messages_scope = rt::room!(ContextualVariable_TorqueMessages_aba8_Scope);
    ContextualVariable_TorqueMessages_aba8_Scope::ctor(&raw mut messages_scope);
    let _messages_scope = rt::guard(&raw mut messages_scope);
    let mut server_data_scope = rt::room!(ContextualVariable_e067_Scope);
    ContextualVariable_e067_Scope::ctor(&raw mut server_data_scope);
    let _server_data_scope = rt::guard(&raw mut server_data_scope);
    TorqueCompilerResult::ctor(ret);
    let _result = rt::guard(ret);
    'tried: {
        'caught: {
            rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
            rt::ok!(ParseTorque(source), break 'caught);
            if !string::empty(&raw const (*options).layout_json_path) && (*options).use_cpp_layouts {
                rt::ok!(
                    ImportCppLayouts(
                        &raw const (*options).layout_json_path,
                        &raw const (*options).layout_positions_path
                    ),
                    break 'caught
                );
            }
            {
                rt::large_temp!(t_2, TorqueCompilerOptions);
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
            break 'tried;
        }
        return rt::nothing();
    }
    optional_SourceFileMap::__Cr_op_assign_SourceFileMap_ref_0_SourceFileMap_ref_444_700c8(
        &raw mut (*ret).source_file_map,
        ContextualVariable_SourceFileMap_SourceFileMap::Get(),
    );
    LanguageServerData::op_assign(&raw mut (*ret).language_server_data, ContextualVariable_e067::Get());
    vector_TorqueMessage::__Cr_op_assign_vector_TorqueMessage_ref_f7a7f(
        &raw mut (*ret).messages,
        ContextualVariable_TorqueMessages_aba8::Get(),
    );
    _result.forget();
}

pub unsafe fn CompileTorque_vector_string_ref(
    ret: *mut TorqueCompilerResult,
    files: *const vector_string,
    options: *mut TorqueCompilerOptions,
) {
    rt::large!(compiler_options_scope, ContextualVariable_f770_Scope);
    ContextualVariable_f770_Scope::ctor_TorqueCompilerOptions_ref(compiler_options_scope, options);
    let _compiler_options_scope = rt::guard(compiler_options_scope);
    let mut target_architecture = rt::room!(ContextualVariable_6eec_Scope);
    ContextualVariable_6eec_Scope::ctor_bool_ref(&raw mut target_architecture, (*options).force_32bit_output);
    let _target_architecture = rt::guard(&raw mut target_architecture);
    let mut source_map_scope = rt::room!(ContextualVariable_SourceFileMap_SourceFileMap_Scope);
    ContextualVariable_SourceFileMap_SourceFileMap_Scope::ctor_string_ref(
        &raw mut source_map_scope,
        &raw mut (*options).v8_root,
    );
    let _source_map_scope = rt::guard(&raw mut source_map_scope);
    let mut unknown_source_file_scope = rt::room!(ContextualVariable_CurrentSourceFile_SourceId_Scope);
    ContextualVariable_CurrentSourceFile_SourceId_Scope::ctor_SourceId(
        &raw mut unknown_source_file_scope,
        SourceId::Invalid(),
    );
    let _unknown_source_file_scope = rt::guard(&raw mut unknown_source_file_scope);
    let mut ast_scope = rt::room!(ContextualVariable_CurrentAst_Ast_Scope);
    ContextualVariable_CurrentAst_Ast_Scope::ctor(&raw mut ast_scope);
    let _ast_scope = rt::guard(&raw mut ast_scope);
    let mut messages_scope = rt::room!(ContextualVariable_TorqueMessages_aba8_Scope);
    ContextualVariable_TorqueMessages_aba8_Scope::ctor(&raw mut messages_scope);
    let _messages_scope = rt::guard(&raw mut messages_scope);
    let mut server_data_scope = rt::room!(ContextualVariable_e067_Scope);
    ContextualVariable_e067_Scope::ctor(&raw mut server_data_scope);
    let _server_data_scope = rt::guard(&raw mut server_data_scope);
    TorqueCompilerResult::ctor(ret);
    let _result = rt::guard(ret);
    'tried: {
        'caught: {
            rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
            for path in rt::each(
                vector_string::__Cr_begin_const_b3197(files).__i_,
                vector_string::__Cr_end_const_54b6e(files).__i_,
            ) {
                rt::ok!(ReadAndParseTorqueFile(path), break 'caught);
            }
            if !string::empty(&raw const (*options).layout_json_path) && (*options).use_cpp_layouts {
                rt::ok!(
                    ImportCppLayouts(
                        &raw const (*options).layout_json_path,
                        &raw const (*options).layout_positions_path
                    ),
                    break 'caught
                );
            }
            {
                rt::large_temp!(t_1, TorqueCompilerOptions);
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
            break 'tried;
        }
        return rt::nothing();
    }
    optional_SourceFileMap::__Cr_op_assign_SourceFileMap_ref_0_SourceFileMap_ref_444_700c8(
        &raw mut (*ret).source_file_map,
        ContextualVariable_SourceFileMap_SourceFileMap::Get(),
    );
    LanguageServerData::op_assign(&raw mut (*ret).language_server_data, ContextualVariable_e067::Get());
    vector_TorqueMessage::__Cr_op_assign_vector_TorqueMessage_ref_f7a7f(
        &raw mut (*ret).messages,
        ContextualVariable_TorqueMessages_aba8::Get(),
    );
    _result.forget();
}

pub unsafe fn CompileTorqueForKythe(
    ret: *mut TorqueCompilerResult,
    units: *mut vector_TorqueCompilationUnit,
    options: *mut TorqueCompilerOptions,
    consumer: *mut KytheConsumer,
) {
    rt::large!(compiler_options_scope, ContextualVariable_f770_Scope);
    ContextualVariable_f770_Scope::ctor_TorqueCompilerOptions_ref(compiler_options_scope, options);
    let _compiler_options_scope = rt::guard(compiler_options_scope);
    let mut target_architecture = rt::room!(ContextualVariable_6eec_Scope);
    ContextualVariable_6eec_Scope::ctor_bool_ref(&raw mut target_architecture, (*options).force_32bit_output);
    let _target_architecture = rt::guard(&raw mut target_architecture);
    let mut source_map_scope = rt::room!(ContextualVariable_SourceFileMap_SourceFileMap_Scope);
    ContextualVariable_SourceFileMap_SourceFileMap_Scope::ctor_string_ref(
        &raw mut source_map_scope,
        &raw mut (*options).v8_root,
    );
    let _source_map_scope = rt::guard(&raw mut source_map_scope);
    let mut unknown_source_file_scope = rt::room!(ContextualVariable_CurrentSourceFile_SourceId_Scope);
    ContextualVariable_CurrentSourceFile_SourceId_Scope::ctor_SourceId(
        &raw mut unknown_source_file_scope,
        SourceId::Invalid(),
    );
    let _unknown_source_file_scope = rt::guard(&raw mut unknown_source_file_scope);
    let mut ast_scope = rt::room!(ContextualVariable_CurrentAst_Ast_Scope);
    ContextualVariable_CurrentAst_Ast_Scope::ctor(&raw mut ast_scope);
    let _ast_scope = rt::guard(&raw mut ast_scope);
    let mut messages_scope = rt::room!(ContextualVariable_TorqueMessages_aba8_Scope);
    ContextualVariable_TorqueMessages_aba8_Scope::ctor(&raw mut messages_scope);
    let _messages_scope = rt::guard(&raw mut messages_scope);
    let mut server_data_scope = rt::room!(ContextualVariable_e067_Scope);
    ContextualVariable_e067_Scope::ctor(&raw mut server_data_scope);
    let _server_data_scope = rt::guard(&raw mut server_data_scope);
    rt::large!(kythe_scope, ContextualVariable_KytheData_KytheData_Scope);
    ContextualVariable_KytheData_KytheData_Scope::ctor(kythe_scope);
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
                    rt::temp!(t_1, string);
                    SourceFileMap::AddSource({
                        string::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const (*unit).source_file_path);
                        t_1.live()
                    })
                };
                let mut source_id_scope = rt::room!(ContextualVariable_CurrentSourceFile_SourceId_Scope);
                ContextualVariable_CurrentSourceFile_SourceId_Scope::ctor_SourceId_ref(
                    &raw mut source_id_scope,
                    source_id,
                );
                let _source_id_scope = rt::guard(&raw mut source_id_scope);
                rt::ok!(ParseTorque(&raw const (*unit).file_content), break 'caught);
            }
            {
                rt::large_temp!(t_2, TorqueCompilerOptions);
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
            break 'tried;
        }
        return rt::nothing();
    }
    optional_SourceFileMap::__Cr_op_assign_SourceFileMap_ref_0_SourceFileMap_ref_444_700c8(
        &raw mut (*ret).source_file_map,
        ContextualVariable_SourceFileMap_SourceFileMap::Get(),
    );
    LanguageServerData::op_assign(&raw mut (*ret).language_server_data, ContextualVariable_e067::Get());
    vector_TorqueMessage::__Cr_op_assign_vector_TorqueMessage_ref_f7a7f(
        &raw mut (*ret).messages,
        ContextualVariable_TorqueMessages_aba8::Get(),
    );
    _result.forget();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueCompilerOptions {
    pub output_directory: string,
    pub v8_root: string,
    pub collect_language_server_data: bool,
    pub collect_kythe_data: bool,
    pub output_tsa: bool,
    // Writes the macros and builtins as Rust, and nothing else.
    pub output_rust: bool,
    // dcheck(...) are only generated for debug builds. To provide
    // language server support for statements inside dchecks, this flag
    // can force generate them.
    pub force_assert_statements: bool,
    // Forge (Google3) can only run 64-bit executables. As Torque runs as part
    // of the build process, we need a "cross-compile" mode when we target 32-bit
    // architectures. Note that this does not needed in Chromium/V8 land, since we
    // always build with the same bit width as the target architecture.
    pub force_32bit_output: bool,
    // Adds extra comments in output that show Torque intermediate representation.
    pub annotate_ir: bool,
    // Strips the v8-root in case the source path contains it as a prefix.
    pub strip_v8_root: bool,
    // Generates DWARF line info for Torque files.
    pub torque_dwarf: bool,
    // Path to the metagen layout JSON (layouts.json). When set, the C++
    // layouts it describes are verified against the Torque class layouts
    // after type finalization; any difference is a compile error. Empty
    // disables the check.
    pub layout_json_path: string,
    // Takes the layouts of @cppObjectLayoutDefinition classes from the
    // layout JSON: their .tq field blocks are replaced by fields built from
    // the JSON records, after a strict comparison shows both describe the
    // same layout. Off is the legacy mode, where the .tq field blocks stay
    // authoritative and are only verified. Requires layout_json_path. This
    // is the transition switch; the .tq field blocks will be deleted once
    // the flag has been on by default for a while.
    pub use_cpp_layouts: bool,
    // Optional path to the positions JSON (layout-positions.json) with
    // per-member C++ source positions for diagnostics. The layout JSON has
    // no positions so it only changes when a layout changes; this file
    // changes when declaration positions change.
    pub layout_positions_path: string,
    // Emits #pragma kythe_inline_metadata annotations in generated C++ files.
    pub kythe_inline_metadata: bool,
    pub kythe_default_corpus: string,
}

impl rt::Destroy for TorqueCompilerOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueCompilerOptions) { TorqueCompilerOptions::dtor(this) }
}

impl TorqueCompilerOptions {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        string::ctor_0(&raw mut (*this).output_directory, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        string::ctor_0(&raw mut (*this).v8_root, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        (*this).collect_language_server_data = false;
        (*this).collect_kythe_data = false;
        (*this).output_tsa = false;
        (*this).output_rust = false;
        (*this).force_assert_statements = false;
        (*this).force_32bit_output = false;
        (*this).annotate_ir = false;
        (*this).strip_v8_root = false;
        (*this).torque_dwarf = false;
        string::ctor_0(&raw mut (*this).layout_json_path, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        (*this).use_cpp_layouts = false;
        string::ctor_0(&raw mut (*this).layout_positions_path, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        (*this).kythe_inline_metadata = false;
        string::ctor_0(&raw mut (*this).kythe_default_corpus, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn ctor_TorqueCompilerOptions_ref(this: *mut Self, p1: *const Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).output_directory, &raw const (*p1).output_directory);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).v8_root, &raw const (*p1).v8_root);
        (*this).collect_language_server_data = (*p1).collect_language_server_data;
        (*this).collect_kythe_data = (*p1).collect_kythe_data;
        (*this).output_tsa = (*p1).output_tsa;
        (*this).output_rust = (*p1).output_rust;
        (*this).force_assert_statements = (*p1).force_assert_statements;
        (*this).force_32bit_output = (*p1).force_32bit_output;
        (*this).annotate_ir = (*p1).annotate_ir;
        (*this).strip_v8_root = (*p1).strip_v8_root;
        (*this).torque_dwarf = (*p1).torque_dwarf;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).layout_json_path, &raw const (*p1).layout_json_path);
        (*this).use_cpp_layouts = (*p1).use_cpp_layouts;
        string::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).layout_positions_path,
            &raw const (*p1).layout_positions_path,
        );
        (*this).kythe_inline_metadata = (*p1).kythe_inline_metadata;
        string::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).kythe_default_corpus,
            &raw const (*p1).kythe_default_corpus,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).kythe_default_corpus);
        string::dtor(&raw mut (*this).layout_positions_path);
        string::dtor(&raw mut (*this).layout_json_path);
        string::dtor(&raw mut (*this).v8_root);
        string::dtor(&raw mut (*this).output_directory);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueCompilerResult {
    // Map translating SourceIds to filenames. This field is
    // set on errors, so the SourcePosition of the error can be
    // resolved.
    pub source_file_map: optional_SourceFileMap,
    // Eagerly collected data needed for the LanguageServer.
    // Set the corresponding options flag to enable.
    pub language_server_data: LanguageServerData,
    // Errors collected during compilation.
    pub messages: vector_TorqueMessage,
}

impl rt::Destroy for TorqueCompilerResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueCompilerResult) { TorqueCompilerResult::dtor(this) }
}

impl TorqueCompilerResult {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).source_file_map = optional_SourceFileMap::new();
        LanguageServerData::ctor(&raw mut (*this).language_server_data);
        (*this).messages = vector_TorqueMessage::new();
    }

    #[inline]
    pub unsafe fn ctor_TorqueCompilerResult_ref(this: *mut Self, p1: *mut Self) {
        optional_SourceFileMap::ctor(&raw mut (*this).source_file_map, &raw mut (*p1).source_file_map);
        LanguageServerData::ctor_LanguageServerData_ref(
            &raw mut (*this).language_server_data,
            &raw mut (*p1).language_server_data,
        );
        (*this).messages = vector_TorqueMessage::new_vector_TorqueMessage_ref(&raw mut (*p1).messages);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_TorqueMessage::dtor(&raw mut (*this).messages);
        LanguageServerData::dtor(&raw mut (*this).language_server_data);
        optional_SourceFileMap::dtor(&raw mut (*this).source_file_map);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueCompilationUnit {
    pub source_file_path: string,
    pub file_content: string,
}
