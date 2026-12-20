// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/implementation-visitor.cc, src/torque/implementation-visitor.h

use crate::imports::{base64_length_from_binary, binary_to_base64};
use crate::lib::__algorithm::replace_if::replace_if___wrap_iter_i8_ptr_Lambda_i8;
use crate::lib::__algorithm::unique_copy::unique_copy_1eb8;
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_string_ptr;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__optional_storage_base_string, optional_i32, optional_string, optional_usize};
use crate::lib::__optional::swap::{swap_Binding_LocalLabel_ptr_0, swap_Binding_LocalValue_ptr_0};
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::__tree::__tree_const_iterator_string_3d7e;
use crate::lib::__utility::pair::{pair_const_string_string, pair_string_string};
use crate::lib::__vector::vector::{vector_string, vector_usize};
use crate::lib::ctype::isspace;
use crate::lib::initializer_list::initializer_list_string;
use crate::lib::iomanip::__Cr_setprecision_i32_5d1db;
use crate::lib::ios::{dec, hex};
use crate::lib::map::{__map_iterator_5ad6, map_string_string};
use crate::lib::set::set_string;
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3667,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref, string,
};
use crate::lib::string_view::string_view;
use crate::lib::third_party::simdutf::simdutf::base64_default;
use crate::src::base::logging::{CmpNEImpl_usize_usize, V8_Fatal, kUnreachableCodeMessage};
use crate::src::torque::ast::{
    AssertStatement, AssignmentExpression, AssumeTypeImpossibleExpression, Ast, AstNode, BlockStatement,
    BreakStatement, CallExpression, CallMethodExpression, ConditionalExpression, ContinueStatement, DebugStatement,
    DereferenceExpression, ElementAccessExpression, Expression, ExpressionStatement, FieldAccessExpression,
    FloatingPointLiteralExpression, ForLoopStatement, GotoStatement, Identifier, IdentifierExpression, IfStatement,
    IncrementDecrementExpression, IntegerLiteralExpression, IntrinsicCallExpression, IsDeferred, LocationExpression,
    LogicalAndExpression, LogicalOrExpression, MakeNode_Identifier_const_i8_ptr, NewExpression, ParameterList,
    ReturnStatement, SpreadExpression, Statement, StatementExpression, StringLiteralExpression, StructExpression,
    TailCallStatement, TryLabelExpression, TypeswitchStatement, VarDeclarationStatement, WhileStatement,
    assert_statement_assert_kind, ast_node_kind, debug_statement_kind, increment_decrement_operator,
    kThisParameterName,
};
use crate::src::torque::cc_generator::CCGenerator;
use crate::src::torque::cfg::{Block, CfgAssembler, CfgAssemblerScopedTemporaryBlock};
use crate::src::torque::constants::{
    FieldSynchronization, STATIC_ASSERT_MACRO_STRING, TORQUE_INTERNAL_NAMESPACE_STRING, field_synchronization,
};
use crate::src::torque::copies::lib::__algorithm::any_of::any_of___wrap_iter_string_ptr_Lambda;
use crate::src::torque::copies::lib::__algorithm::find::find_7944;
use crate::src::torque::copies::lib::__algorithm::min_element::{
    __Cr_min_element___wrap_iter_usize_ptr_Lambda___wrap_iter_usize_ptr___wrap_iter_usize_ptr_Lam_21ddd,
    __Cr_min_element___wrap_iter_usize_ptr_Lambda___wrap_iter_usize_ptr___wrap_iter_usize_ptr_Lam_a12ef,
};
use crate::src::torque::copies::lib::__functional::function::{
    __Cr_function_fn_43edc, __Cr_function_fn_be217, __Cr_function_fn_c4f1c,
};
use crate::src::torque::copies::lib::__iterator::back_insert_iterator::back_inserter_string;
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Field_ptr, __wrap_iter_const_Identifier_ptr_ptr, __wrap_iter_const_Type_ptr_ptr,
    __wrap_iter_const_VisitResult_ptr, op_eq___wrap_iter_Field_ptr_ref, op_eq___wrap_iter_Type_ptr_ptr_ref,
    op_eq___wrap_iter_const_Type_ptr_ptr_ref,
};
use crate::src::torque::copies::lib::__memory::shared_ptr::{
    make_shared_acff, op_eq_const_LocationReference, shared_ptr_const_LocationReference,
};
use crate::src::torque::copies::lib::__memory::unique_ptr::{make_unique_310f, make_unique_3448, make_unique_841e};
use crate::src::torque::copies::lib::__optional::optional::{
    __optional_destruct_base_IncludeGuardScope_0, __optional_storage_base_ClassFieldIndexInfo,
    __optional_storage_base_LocationReference, __optional_storage_base_SourcePosition,
    __optional_storage_base_SpecializationKey_GenericType, __optional_storage_base_VisitResult,
    optional_Binding_LocalLabel, optional_Binding_LocalLabel_ptr, optional_Binding_LocalValue_ptr, optional_BitField,
    optional_Block_ptr, optional_Builtin_ptr, optional_Callable_ptr, optional_CfgAssembler,
    optional_ClassFieldIndexInfo, optional_Expression_ptr, optional_IncludeGuardScope, optional_Kind,
    optional_LocationReference, optional_SourceId, optional_SourcePosition, optional_StackRange,
    optional_Stack_const_Type_ptr, optional_Stack_string, optional_Statement_ptr, optional_TypeExpression_ptr,
    optional_VarDeclarationStatement_ptr, optional_VisitResult, optional_const_AggregateType_ptr,
    optional_const_ClassType_ptr, optional_const_StructType_ptr, optional_const_Type_ptr, optional_function_fn,
    optional_tuple_usize_string,
};
use crate::src::torque::copies::lib::__tree::{
    __tree_const_iterator_CppInclude_d6fb, __tree_const_iterator_SourceId_0310,
    op_ne___tree_const_iterator_CppInclude_d6fb_ref, op_ne___tree_const_iterator_SourceId_0310_ref,
    op_ne___tree_const_iterator_string_3d7e_ref,
};
use crate::src::torque::copies::lib::__utility::pair::{
    get_0_const_string_string, get_1_const_string_string, make_pair_bc82, make_pair_string_string,
    pair_GenericCallable_ptr_string, pair_const_string_LocalValue,
};
use crate::src::torque::copies::lib::__vector::vector::{
    LabelDeclarationVector, vector_Binding_LocalLabel_ptr, vector_BitField, vector_Block_ptr, vector_Declarable_ptr,
    vector_Entry, vector_EnumDescription, vector_Expression_ptr, vector_Field, vector_Identifier_ptr,
    vector_KytheInlineMetadata, vector_Method_ptr, vector_NameAndExpression, vector_Signature, vector_SourceId,
    vector_Statement_ptr, vector_TemplateParameter, vector_TypeExpression_ptr, vector_VisitResult,
    vector_const_BuiltinPointerType_ptr, vector_const_ClassType_ptr, vector_const_Type_ptr,
    vector_optional_const_Type_ptr, vector_pair_GenericCallable_ptr_string, vector_pair_TorqueMacro_ptr_SourceId,
    vector_unique_ptr_AggregateType, vector_unique_ptr_Binding_LocalLabel, vector_unique_ptr_Binding_LocalValue,
    vector_unique_ptr_BitFieldStructType, vector_unique_ptr_Declarable,
};
use crate::src::torque::copies::lib::initializer_list::{
    initializer_list_TemplateParameter, initializer_list_VisitResult, initializer_list_const_Type_ptr,
};
use crate::src::torque::copies::lib::iomanip::op_shl_i8_char_traits_i8;
use crate::src::torque::copies::lib::map::{
    __map_const_iterator_12b0, __map_const_iterator_40ab, map_string_LocalValue, map_string_VisitResult,
    op_eq___map_const_iterator_40ab_ref, op_ne___map_const_iterator_12b0_ref, op_ne___map_const_iterator_40ab_ref,
    op_ne___map_iterator_5ad6_ref,
};
use crate::src::torque::copies::lib::set::{set_CppInclude, set_SourceId};
use crate::src::torque::copies::lib::tuple::{
    get_1_usize_string, tie_usize_string, tuple_usize_ref_string_ref, tuple_usize_string,
};
use crate::src::torque::copies::lib::unordered_map::{
    op_eq___hash_map_const_iterator_9ba8_ref, unordered_map_9a6c, unordered_map_string_06d4, unordered_map_string_e2d2,
};
use crate::src::torque::copies::lib::unordered_set::unordered_set_const_Macro_ptr;
use crate::src::torque::copies::src::base::contextual::{
    ContextualVariable_5d6f, ContextualVariable_5d6f_Scope, ContextualVariable_6175, ContextualVariable_6175_Scope,
    ContextualVariable_6d75, ContextualVariable_6d75_Scope, ContextualVariable_CurrentCallable_Callable_ptr,
    ContextualVariable_CurrentCallable_Callable_ptr_Scope, ContextualVariable_CurrentScope_Scope_ptr_Scope,
    ContextualVariable_CurrentSourceFile_SourceId, ContextualVariable_b6f4, ContextualVariable_b6f4_Scope,
    ContextualVariable_e4cb, ContextualVariable_e4cb_Scope,
};
use crate::src::torque::copies::src::base::flags::{
    FieldSections, Flags_ClassificationFlag_i32, op_and_FieldSections_ref_FieldSectionType,
    op_and_Flags_ClassificationFlag_i32_ref_Classification,
};
use crate::src::torque::copies::src::base::logging::{CmpEQImpl_35ac, CmpEQImpl_VisitResult_ref_VisitResult_ref};
use crate::src::torque::cpp_builder::{Class, File, Function, TemplateParameter};
use crate::src::torque::csa_generator::CSAGenerator;
use crate::src::torque::declarable::{
    Builtin, Callable, Callable_vtable, Declarable, ExternConstant, ExternMacro, GenericCallable,
    GenericDeclarable_Callable_ptr_6e9c, Intrinsic, Macro, Method, Namespace, NamespaceConstant, OutputType,
    QualifiedName, RuntimeFunction, TorqueMacro, TypeAlias, Value, op_shl_Callable_ref, op_shl_QualifiedName_ref,
    output_type,
};
use crate::src::torque::declaration_visitor::DeclarationVisitor;
use crate::src::torque::declarations::{
    Declarations, kBreakLabelName, kCatchLabelName, kContinueLabelName, kFromConstexprMacroName, kMacroEndLabelName,
};
use crate::src::torque::global_context::{
    CppInclude, GlobalContext, GlobalContext_KytheInlineMetadata, GlobalContext_PerFileStreams, TargetArchitecture,
};
use crate::src::torque::instructions::{
    AbortInstruction, AbortInstruction_Kind, CallBuiltinInstruction, CallBuiltinPointerInstruction,
    CallCsaMacroAndBranchInstruction, CallCsaMacroInstruction, CallIntrinsicInstruction, CallRuntimeInstruction,
    ConstexprBranchInstruction, GotoExternalInstruction, Instruction, LoadBitFieldInstruction,
    LoadReferenceInstruction, MakeLazyNodeInstruction, NamespaceConstantInstruction, PushBuiltinPointerInstruction,
    PushUninitializedInstruction, ReturnInstruction, StoreBitFieldInstruction, StoreReferenceInstruction,
    UnsafeCastInstruction, abort_instruction_kind,
};
use crate::src::torque::kythe_data::KytheData;
use crate::src::torque::parameter_difference::ParameterDifference;
use crate::src::torque::rust_generator::{RustBorder, RustGenerator};
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::{LineAndColumn, PositionAsString, SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::type_inference::TypeArgumentInference;
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::type_visitor::TypeVisitor;
use crate::src::torque::types::{
    AggregateType, BitField, BitFieldStructType, BuiltinPointerType, ClassType, Field, IsAssignableFrom,
    LabelDeclaration, LowerParameterTypes, LowerType, LoweredSlotCount, ParameterTypes, PrintSignature,
    ProjectStructField, Signature, SizeOf, SpecializationKey_GenericCallable, StructType, SubtractType, TopType, Type,
    TypeBase, Type_vtable, VisitResult, VisitResultVector, op_shl, op_shl_vector_const_Type_ptr_ref,
    struct_type_classification_flag,
};
use crate::src::torque::utils::{
    BottomOffset, CamelifyString, CapifyStringWithUnderscores, Error_i8_array_ref_5592, Error_i8_array_ref_6b3f,
    Error_i8_array_ref_7a78, Error_i8_array_ref_96dd, Error_i8_array_ref_9856, Error_i8_array_ref_dea4,
    Error_i8_array_ref_ece4, Error_i8_array_ref_fa46, Error_string, IncludeGuardScope, Lint_i8_array_ref_87a3,
    Lint_string_3e02, Lint_string_ebb1, ListPrintAdaptor_vector_const_Type_ptr_Lambda, MessageBuilder, NamespaceScope,
    NullOStream, PrintCommaSeparatedList_fn_ref_vector_const_Type_ptr, PrintCommaSeparatedList_vector_string,
    PrintList_vector_const_Type_ptr, ReplaceFileContentsIfDifferent, ReportError_ClassType_ref_i8_array_ref,
    ReportError_i8_array_ref_1b08, ReportError_i8_array_ref_1bf5, ReportError_i8_array_ref_235b,
    ReportError_i8_array_ref_540f, ReportError_i8_array_ref_61e3, ReportError_i8_array_ref_78d3,
    ReportError_i8_array_ref_8738, ReportError_i8_array_ref_95f3, ReportError_i8_array_ref_Identifier_ptr_ref,
    ReportError_i8_array_ref_Macro_ref, ReportError_i8_array_ref_a16c, ReportError_i8_array_ref_b068,
    ReportError_i8_array_ref_c0bf, ReportError_i8_array_ref_const_string, ReportError_i8_array_ref_d0be,
    ReportError_i8_array_ref_dd97, ReportError_i8_array_ref_f581, ReportError_i8_array_ref_f9f8, ReportError_string,
    ResidueClass, StackRange, Stack_const_Type_ptr, Stack_string, StartsWithSingleUnderscore, StringEndsWith,
    StringLiteralQuote, StringLiteralUnquote, StringStartsWith, ToString_SourcePosition_ref, ToString_usize,
    TorqueAbortCompilation, UnderlinifyPath, torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_27a71,
    torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_8a6f8, torque_Error_i8_array_ref_i8_array_ref_80_522a9,
    torque_Error_i8_array_ref_i8_array_ref_80_6497d, torque_Error_i8_array_ref_i8_array_ref_80_b1e46,
    torque_Error_i8_array_ref_i8_array_ref_80_bc2b4, torque_Error_i8_array_ref_i8_array_ref_80_f4869,
    torque_Error_i8_array_ref_i8_array_ref_80_fe044, torque_Lint_i8_array_ref_i8_array_ref_84_2b12d,
    torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_141ed,
    torque_ReportError_i8_array_ref_i8_array_ref_95_15ea6, torque_ReportError_i8_array_ref_i8_array_ref_95_1a318,
    torque_ReportError_i8_array_ref_i8_array_ref_95_2c2b3, torque_ReportError_i8_array_ref_i8_array_ref_95_38e02,
    torque_ReportError_i8_array_ref_i8_array_ref_95_3c1d7, torque_ReportError_i8_array_ref_i8_array_ref_95_65e9e,
    torque_ReportError_i8_array_ref_i8_array_ref_95_6771a, torque_ReportError_i8_array_ref_i8_array_ref_95_6ad30,
    torque_ReportError_i8_array_ref_i8_array_ref_95_79d31, torque_ReportError_i8_array_ref_i8_array_ref_95_7c001,
    torque_ReportError_i8_array_ref_i8_array_ref_95_83fca, torque_ReportError_i8_array_ref_i8_array_ref_95_8adac,
    torque_ReportError_i8_array_ref_i8_array_ref_95_8d569, torque_ReportError_i8_array_ref_i8_array_ref_95_984ff,
    torque_ReportError_i8_array_ref_i8_array_ref_95_9d5df, torque_ReportError_i8_array_ref_i8_array_ref_95_a3216,
    torque_ReportError_i8_array_ref_i8_array_ref_95_ad178, torque_ReportError_i8_array_ref_i8_array_ref_95_b8671,
    torque_ReportError_i8_array_ref_i8_array_ref_95_bfce3, torque_ReportError_i8_array_ref_i8_array_ref_95_c1b5f,
    torque_ReportError_i8_array_ref_i8_array_ref_95_c2b4e, torque_ReportError_i8_array_ref_i8_array_ref_95_c7aae,
    torque_ReportError_i8_array_ref_i8_array_ref_95_ca03d, torque_ReportError_i8_array_ref_i8_array_ref_95_d3c89,
    torque_ReportError_i8_array_ref_i8_array_ref_95_dd1ac, torque_ReportError_i8_array_ref_i8_array_ref_95_de191,
    torque_ReportError_i8_array_ref_i8_array_ref_95_eef64,
    torque_ReportError_i8_array_ref_string_i8_array_ref_string_ref_95_30570,
    torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_20b0e,
    torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_8011b,
    torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_95160,
    torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_e643f,
    torque_ReportError_i8_array_ref_usize_ref_i8_array_ref_usize_ref_95_238d5,
    torque_ReportError_i8_array_ref_usize_ref_i8_array_ref_usize_ref_95_d0308,
    torque_ToString_usize_ref_usize_ref_40_9bf59, torque_ToString_usize_ref_usize_ref_40_c790d,
};
use crate::third_party::libc__::src::src::string::{to_string_i32, to_string_usize};

pub static next_unique_binding_index: rt::Global<usize> = rt::Global::new(0);

pub static BuiltinIncludesMarker: rt::Global<*const i8> = rt::Global::new(c"// __BUILTIN_INCLUDES_MARKER__\n".as_ptr());

pub unsafe fn Base64Encode(ret: *mut string, input: string_view) {
    string::ctor_0_usize(
        ret,
        base64_length_from_binary(input.__Cr_size_const_0a016(), base64_default),
        0,
        rt::zeroed!(allocator_i8),
    );
    let _output = rt::guard(ret);
    let written = binary_to_base64(
        input.__Cr_data_const_9698f(),
        input.__Cr_size_const_0a016(),
        string::data(ret),
        base64_default,
    );
    _output.forget();
}

// Returns the path of `file` as recorded in the Torque CLI invocation (with any
// relative `../` or `./` prefixes stripped), preserving the repository root
// prefix passed via `-v8-root` (e.g. `third_party/v8/HEAD/...`) so that
// generated Kythe VNames match the paths indexed by Kythe extractors.
pub unsafe fn KytheSourceFilePath(ret: *mut string, file: SourceId) {
    let mut abs_path = rt::room!(string);
    SourceFileMap::AbsolutePath(&raw mut abs_path, file);
    let _abs_path = rt::guard(&raw mut abs_path);
    let mut path = string::to_string_view(&raw const abs_path);
    loop {
        if string_view::__Cr_starts_with_i8_ptr_const_2fdc0(&raw const path, c"../".as_ptr()) {
            string_view::__Cr_remove_prefix_usize_c66cb(&raw mut path, 3);
        } else if string_view::__Cr_starts_with_i8_ptr_const_2fdc0(&raw const path, c"./".as_ptr()) {
            string_view::__Cr_remove_prefix_usize_c66cb(&raw mut path, 2);
        } else if string_view::__Cr_starts_with_i8_ptr_const_2fdc0(&raw const path, c"/".as_ptr()) {
            string_view::__Cr_remove_prefix_usize_c66cb(&raw mut path, 1);
        } else {
            break;
        }
    }
    string::ctor_string_view_0(ret, path, rt::zeroed!(allocator_i8));
}

pub unsafe fn EmitKytheInlineMetadata(stream: *mut ostream, rules: *const vector_KytheInlineMetadata) {
    if !GlobalContext::has_kythe_inline_metadata() || vector_KytheInlineMetadata::empty(rules) {
        return;
    }
    let corpus: *const string = GlobalContext::kythe_default_corpus();
    rt::large!(json, stringstream);
    stringstream::ctor(json);
    let _json = rt::guard(json);
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr((json as *mut u8).add(16) as *mut ostream, c"{\n".as_ptr()),
            c"  \"type\": \"kythe0\",\n".as_ptr(),
        ),
        c"  \"meta\": [\n".as_ptr(),
    );
    let mut i: usize = 0;
    while i < vector_KytheInlineMetadata::size(rules) {
        let rule_path: *const string = &raw const (*vector_KytheInlineMetadata::op_index(rules, i)).vname_path;
        if i > 0 {
            op_shl_char_traits_i8_i8_ptr((json as *mut u8).add(16) as *mut ostream, c",\n".as_ptr());
        }
        if (*vector_KytheInlineMetadata::op_index(rules, i)).is_call_anchor {
            op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr((json as *mut u8).add(16) as *mut ostream, c"    {\n".as_ptr()), c"      \"type\": \"anchor_anchor\",\n".as_ptr()), c"      \"target_begin\": ".as_ptr()), (*vector_KytheInlineMetadata::op_index(rules, i)).begin), c",\n".as_ptr()), c"      \"target_end\": ".as_ptr()), (*vector_KytheInlineMetadata::op_index(rules, i)).end), c",\n".as_ptr()), c"      \"source_begin\": ".as_ptr()), (*vector_KytheInlineMetadata::op_index(rules, i)).source_begin), c",\n".as_ptr()), c"      \"source_end\": ".as_ptr()), (*vector_KytheInlineMetadata::op_index(rules, i)).source_end), c",\n".as_ptr()), c"      \"edge\": \"/kythe/edge/ref/call\",\n".as_ptr()), c"      \"source_vname\": {\n".as_ptr()), c"        \"signature\": \"\",\n".as_ptr()), c"        \"corpus\": \"".as_ptr()), corpus), c"\",\n".as_ptr()), c"        \"path\": \"".as_ptr()), rule_path), c"\",\n".as_ptr()), c"        \"language\": \"torque\",\n".as_ptr()), c"        \"root\": \"\"\n".as_ptr()), c"      }\n".as_ptr()), c"    }".as_ptr());
        } else {
            op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr((json as *mut u8).add(16) as *mut ostream, c"    {\n".as_ptr()), c"      \"type\": \"anchor_defines\",\n".as_ptr()), c"      \"begin\": ".as_ptr()), (*vector_KytheInlineMetadata::op_index(rules, i)).begin), c",\n".as_ptr()), c"      \"end\": ".as_ptr()), (*vector_KytheInlineMetadata::op_index(rules, i)).end), c",\n".as_ptr()), c"      \"edge\": \"%/kythe/edge/generates\",\n".as_ptr()), c"      \"vname\": {\n".as_ptr()), c"        \"signature\": \"".as_ptr()), &raw const (*vector_KytheInlineMetadata::op_index(rules, i)).vname_sig), c"\",\n".as_ptr()), c"        \"corpus\": \"".as_ptr()), corpus), c"\",\n".as_ptr()), c"        \"path\": \"".as_ptr()), rule_path), c"\",\n".as_ptr()), c"        \"language\": \"torque\",\n".as_ptr()), c"        \"root\": \"\"\n".as_ptr()), c"      }\n".as_ptr()), c"    }".as_ptr());
        }
        i = i.wrapping_add(1);
    }
    op_shl_char_traits_i8_i8_ptr((json as *mut u8).add(16) as *mut ostream, c"\n  ]\n}\n".as_ptr());
    {
        rt::temp!(t_2, string);
        rt::temp!(t_1, string);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(stream, c"\n#ifdef KYTHE_IS_RUNNING\n".as_ptr()),
                            c"#pragma kythe_inline_metadata \"v8_torque_metadata\"\n".as_ptr(),
                        ),
                        c"#endif\n".as_ptr(),
                    ),
                    c"// v8_torque_metadata ".as_ptr(),
                ),
                {
                    Base64Encode(
                        t_1.p(),
                        string::to_string_view({
                            stringstream::str__const(t_2.p(), json);
                            t_2.live()
                        }),
                    );
                    t_1.live()
                },
            ),
            c"\n".as_ptr(),
        )
    };
}

impl ImplementationVisitor {
    pub unsafe fn Visit_Expression_ptr(ret: *mut VisitResult, this: *mut Self, expr: *mut Expression) {
        let mut scope = rt::room!(ContextualVariable_e4cb_Scope);
        ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(
            &raw mut scope,
            &raw mut (*expr).base.pos,
        );
        let _scope = rt::guard(&raw mut scope);
        match (*expr).base.kind {
            ast_node_kind::kCallExpression => {
                rt::ok!(Self::Visit_CallExpression_ptr(ret, this, CallExpression::cast(expr as *mut AstNode), false));
            }
            ast_node_kind::kCallMethodExpression => {
                rt::ok!(Self::Visit_CallMethodExpression_ptr(
                    ret,
                    this,
                    CallMethodExpression::cast(expr as *mut AstNode)
                ));
            }
            ast_node_kind::kIntrinsicCallExpression => {
                rt::ok!(Self::Visit_IntrinsicCallExpression_ptr(
                    ret,
                    this,
                    IntrinsicCallExpression::cast(expr as *mut AstNode)
                ));
            }
            ast_node_kind::kStructExpression => {
                rt::ok!(Self::Visit_StructExpression_ptr(ret, this, StructExpression::cast(expr as *mut AstNode)));
            }
            ast_node_kind::kLogicalOrExpression => {
                rt::ok!(Self::Visit_LogicalOrExpression_ptr(
                    ret,
                    this,
                    LogicalOrExpression::cast(expr as *mut AstNode)
                ));
            }
            ast_node_kind::kLogicalAndExpression => {
                rt::ok!(Self::Visit_LogicalAndExpression_ptr(
                    ret,
                    this,
                    LogicalAndExpression::cast(expr as *mut AstNode)
                ));
            }
            ast_node_kind::kSpreadExpression => {
                rt::ok!(Self::Visit_SpreadExpression_ptr(ret, this, SpreadExpression::cast(expr as *mut AstNode)));
            }
            ast_node_kind::kConditionalExpression => {
                rt::ok!(Self::Visit_ConditionalExpression_ptr(
                    ret,
                    this,
                    ConditionalExpression::cast(expr as *mut AstNode)
                ));
            }
            ast_node_kind::kIdentifierExpression => {
                rt::ok!(Self::Visit_LocationExpression_ptr(
                    ret,
                    this,
                    IdentifierExpression::cast(expr as *mut AstNode) as *mut LocationExpression
                ));
            }
            ast_node_kind::kStringLiteralExpression => {
                rt::ok!(Self::Visit_StringLiteralExpression_ptr(
                    ret,
                    this,
                    StringLiteralExpression::cast(expr as *mut AstNode)
                ));
            }
            ast_node_kind::kIntegerLiteralExpression => {
                rt::ok!(Self::Visit_IntegerLiteralExpression_ptr(
                    ret,
                    this,
                    IntegerLiteralExpression::cast(expr as *mut AstNode)
                ));
            }
            ast_node_kind::kFloatingPointLiteralExpression => {
                rt::ok!(Self::Visit_FloatingPointLiteralExpression_ptr(
                    ret,
                    this,
                    FloatingPointLiteralExpression::cast(expr as *mut AstNode)
                ));
            }
            ast_node_kind::kFieldAccessExpression => {
                rt::ok!(Self::Visit_FieldAccessExpression_ptr(
                    ret,
                    this,
                    FieldAccessExpression::cast(expr as *mut AstNode)
                ));
            }
            ast_node_kind::kElementAccessExpression => {
                rt::ok!(Self::Visit_LocationExpression_ptr(
                    ret,
                    this,
                    ElementAccessExpression::cast(expr as *mut AstNode) as *mut LocationExpression
                ));
            }
            ast_node_kind::kDereferenceExpression => {
                rt::ok!(Self::Visit_LocationExpression_ptr(
                    ret,
                    this,
                    DereferenceExpression::cast(expr as *mut AstNode) as *mut LocationExpression
                ));
            }
            ast_node_kind::kAssignmentExpression => {
                rt::ok!(Self::Visit_AssignmentExpression_ptr(
                    ret,
                    this,
                    AssignmentExpression::cast(expr as *mut AstNode)
                ));
            }
            ast_node_kind::kIncrementDecrementExpression => {
                rt::ok!(Self::Visit_IncrementDecrementExpression_ptr(
                    ret,
                    this,
                    IncrementDecrementExpression::cast(expr as *mut AstNode)
                ));
            }
            ast_node_kind::kNewExpression => {
                rt::ok!(Self::Visit_NewExpression_ptr(ret, this, NewExpression::cast(expr as *mut AstNode)));
            }
            ast_node_kind::kAssumeTypeImpossibleExpression => {
                rt::ok!(Self::Visit_AssumeTypeImpossibleExpression_ptr(
                    ret,
                    this,
                    AssumeTypeImpossibleExpression::cast(expr as *mut AstNode)
                ));
            }
            ast_node_kind::kStatementExpression => {
                rt::ok!(Self::Visit_StatementExpression_ptr(
                    ret,
                    this,
                    StatementExpression::cast(expr as *mut AstNode)
                ));
            }
            ast_node_kind::kTryLabelExpression => {
                rt::ok!(Self::Visit_TryLabelExpression_ptr(ret, this, TryLabelExpression::cast(expr as *mut AstNode)));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    pub unsafe fn Visit_Statement_ptr(this: *mut Self, stmt: *mut Statement) -> *const Type {
        let mut scope = rt::room!(ContextualVariable_e4cb_Scope);
        ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(
            &raw mut scope,
            &raw mut (*stmt).base.pos,
        );
        let _scope = rt::guard(&raw mut scope);
        let _stack_scope = rt::scoped(ImplementationVisitor_StackScope::new(this));
        let mut result = std::ptr::null::<Type>();
        match (*stmt).base.kind {
            ast_node_kind::kBlockStatement => {
                result = rt::ok!(Self::Visit_BlockStatement_ptr(this, BlockStatement::cast(stmt as *mut AstNode)));
            }
            ast_node_kind::kExpressionStatement => {
                result =
                    rt::ok!(Self::Visit_ExpressionStatement_ptr(this, ExpressionStatement::cast(stmt as *mut AstNode)));
            }
            ast_node_kind::kIfStatement => {
                result = rt::ok!(Self::Visit_IfStatement_ptr(this, IfStatement::cast(stmt as *mut AstNode)));
            }
            ast_node_kind::kWhileStatement => {
                result = rt::ok!(Self::Visit_WhileStatement_ptr(this, WhileStatement::cast(stmt as *mut AstNode)));
            }
            ast_node_kind::kTypeswitchStatement => {
                result = Self::Visit_TypeswitchStatement_ptr(this, TypeswitchStatement::cast(stmt as *mut AstNode));
            }
            ast_node_kind::kForLoopStatement => {
                result = rt::ok!(Self::Visit_ForLoopStatement_ptr(this, ForLoopStatement::cast(stmt as *mut AstNode)));
            }
            ast_node_kind::kBreakStatement => {
                result = rt::ok!(Self::Visit_BreakStatement_ptr(this, BreakStatement::cast(stmt as *mut AstNode)));
            }
            ast_node_kind::kContinueStatement => {
                result =
                    rt::ok!(Self::Visit_ContinueStatement_ptr(this, ContinueStatement::cast(stmt as *mut AstNode)));
            }
            ast_node_kind::kReturnStatement => {
                result = rt::ok!(Self::Visit_ReturnStatement_ptr(this, ReturnStatement::cast(stmt as *mut AstNode)));
            }
            ast_node_kind::kDebugStatement => {
                result = rt::ok!(Self::Visit_DebugStatement_ptr(this, DebugStatement::cast(stmt as *mut AstNode)));
            }
            ast_node_kind::kAssertStatement => {
                result = rt::ok!(Self::Visit_AssertStatement_ptr(this, AssertStatement::cast(stmt as *mut AstNode)));
            }
            ast_node_kind::kTailCallStatement => {
                result =
                    rt::ok!(Self::Visit_TailCallStatement_ptr(this, TailCallStatement::cast(stmt as *mut AstNode)));
            }
            ast_node_kind::kVarDeclarationStatement => {
                result = rt::ok!(Self::Visit_VarDeclarationStatement_ptr(
                    this,
                    VarDeclarationStatement::cast(stmt as *mut AstNode)
                ));
            }
            ast_node_kind::kGotoStatement => {
                result = rt::ok!(Self::Visit_GotoStatement_ptr(this, GotoStatement::cast(stmt as *mut AstNode)));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        result
    }

    pub unsafe fn BeginGeneratedFiles(this: *mut Self) {
        let mut contains_class_asserts = rt::room!(set_SourceId);
        set_SourceId::ctor(&raw mut contains_class_asserts);
        let _contains_class_asserts = rt::guard(&raw mut contains_class_asserts);
        {
            let mut range_1 = rt::room!(vector_const_ClassType_ptr);
            TypeOracle::GetClasses(&raw mut range_1);
            let ___range2 = rt::guard(&raw mut range_1);
            for type_ in rt::values(
                vector_const_ClassType_ptr::begin(&raw mut range_1).__i_,
                vector_const_ClassType_ptr::end(&raw mut range_1).__i_,
            ) {
                if ClassType::ShouldGenerateCppObjectLayoutDefinitionAsserts(type_) {
                    set_SourceId::__Cr_insert_SourceId_ref_42a83(
                        &raw mut contains_class_asserts,
                        &mut ClassType::AttributedToFile(type_),
                    );
                }
            }
        }
        {
            let mut range_2 = rt::room!(vector_SourceId);
            SourceFileMap::AllSources(&raw mut range_2);
            let ___range2_2 = rt::guard(&raw mut range_2);
            for source in
                rt::values(vector_SourceId::begin(&raw mut range_2).__i_, vector_SourceId::end(&raw mut range_2).__i_)
            {
                let streams: *mut GlobalContext_PerFileStreams = GlobalContext::GeneratedPerFile(source);
                // Output beginning of CSA .cc file.
                let file: *mut File = &raw mut (*streams).csa_cc;
                let range_3: *const set_CppInclude = GlobalContext::CppIncludes();
                let mut begin_3 = set_CppInclude::begin(range_3);
                let end_3 = set_CppInclude::end(range_3);
                while op_ne___tree_const_iterator_CppInclude_d6fb_ref(begin_3, end_3) {
                    let include: *const CppInclude =
                        __tree_const_iterator_CppInclude_d6fb::op_deref(&raw const begin_3);
                    if CppInclude::csa_selected(include) {
                        {
                            rt::temp!(t_1, string);
                            File::cpp_op_shl_i8_array_i8_array_ref_194_9bb7a(
                                File::op_shl_string(
                                    File::cpp_op_shl_i8_array_i8_array_ref_194_e63c5(
                                        file,
                                        c"#include ".as_ptr() as *const [i8; 10],
                                    ),
                                    {
                                        StringLiteralQuote(t_1.p(), &raw const (*include).include_path);
                                        t_1.live()
                                    },
                                ),
                                c"\n".as_ptr() as *const [i8; 2],
                            )
                        };
                    }
                    __tree_const_iterator_CppInclude_d6fb::op_inc(&raw mut begin_3);
                }
                File::cpp_op_shl_i8_array_i8_array_ref_194_59c9b(
                    file,
                    c"#include \"src/codegen/code-stub-assembler-inl.h\"\n".as_ptr() as *const [i8; 50],
                );
                File::cpp_op_shl_i8_array_i8_array_ref_194_398b8(
                    file,
                    c"// Required Builtins:\n".as_ptr() as *const [i8; 23],
                );
                {
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    File::op_shl_string(file, {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_2.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_3740(
                                    t_3.p(),
                                    c"#include \"torque-generated/".as_ptr(),
                                    {
                                        rt::ok!(SourceFileMap::PathFromV8RootWithoutExtension(t_4.p(), source));
                                        t_4.live()
                                    },
                                );
                                t_3.live()
                            },
                            c"-tq-csa.h\"\n".as_ptr(),
                        );
                        t_2.live()
                    })
                };
                // Now that required include files are collected while generating the
                // file, we only know the full set at the end. Insert a marker here that
                // is replaced with the list of includes at the very end.
                // TODO(nicohartmann@): This is not the most beautiful way to do this,
                // replace once the cpp file builder is available, where this can be
                // handled easily.
                File::op_shl_const_i8_ptr(file, *BuiltinIncludesMarker.p());
                File::cpp_op_shl_i8_array_i8_array_ref_194_9bb7a(file, c"\n".as_ptr() as *const [i8; 2]);
                {
                    rt::temp!(t_5, string);
                    rt::temp!(t_6, string);
                    File::BeginNamespace_string(
                        &raw mut (*streams).csa_cc,
                        {
                            string::ctor_0(t_5.p(), c"v8".as_ptr(), rt::zeroed!(allocator_i8));
                            t_5.live()
                        },
                        {
                            string::ctor_0(t_6.p(), c"internal".as_ptr(), rt::zeroed!(allocator_i8));
                            t_6.live()
                        },
                    );
                }
                op_shl_char_traits_i8_i8_ptr(
                    (&raw mut (*streams).csa_ccfile as *mut u8).add(16) as *mut ostream,
                    c"\n".as_ptr(),
                );
                // Output beginning of CSA .h file.
                {
                    let file: *mut File = &raw mut (*streams).csa_header;
                    let mut header_define = rt::room!(string);
                    {
                        rt::temp!(t_9, string);
                        rt::temp!(t_8, string);
                        rt::temp!(t_7, string);
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            &raw mut header_define,
                            {
                                op_add_i8_char_traits_i8_allocator_i8_3740(
                                    t_7.p(),
                                    c"V8_GEN_TORQUE_GENERATED_".as_ptr(),
                                    {
                                        UnderlinifyPath(t_8.p(), {
                                            string::__Cr_ctor_string_ref_366d5(
                                                t_9.p(),
                                                SourceFileMap::PathFromV8Root(source),
                                            );
                                            t_9.live()
                                        });
                                        t_8.live()
                                    },
                                );
                                t_7.live()
                            },
                            c"_CSA_H_".as_ptr(),
                        );
                    }
                    let _header_define = rt::guard(&raw mut header_define);
                    File::BeginIncludeGuard(&raw mut (*streams).csa_header, &raw const header_define);
                    File::cpp_op_shl_i8_array_i8_array_ref_194_c80a3(
                        file,
                        c"#include \"src/builtins/torque-csa-header-includes.h\"\n".as_ptr() as *const [i8; 54],
                    );
                    File::cpp_op_shl_i8_array_i8_array_ref_194_9bb7a(file, c"\n".as_ptr() as *const [i8; 2]);
                    {
                        rt::temp!(t_10, string);
                        rt::temp!(t_11, string);
                        File::BeginNamespace_string(
                            &raw mut (*streams).csa_header,
                            {
                                string::ctor_0(t_10.p(), c"v8".as_ptr(), rt::zeroed!(allocator_i8));
                                t_10.live()
                            },
                            {
                                string::ctor_0(t_11.p(), c"internal".as_ptr(), rt::zeroed!(allocator_i8));
                                t_11.live()
                            },
                        );
                    }
                    op_shl_char_traits_i8_i8_ptr(
                        (&raw mut (*streams).csa_headerfile as *mut u8).add(16) as *mut ostream,
                        c"\n".as_ptr(),
                    );
                }
                // Output beginning of class definition .cc file.
                let file: *mut File = &raw mut (*streams).class_definition_cc;
                if set_SourceId::count(&raw const contains_class_asserts, &raw const source) != 0 {
                    {
                        rt::temp!(t_12, string);
                        File::cpp_op_shl_i8_array_i8_array_ref_194_8a6ed(
                            File::op_shl_string(
                                File::cpp_op_shl_i8_array_i8_array_ref_194_c1217(
                                    file,
                                    c"#include \"".as_ptr() as *const [i8; 11],
                                ),
                                {
                                    rt::ok!(SourceFileMap::PathFromV8RootWithoutExtension(t_12.p(), source));
                                    t_12.live()
                                },
                            ),
                            c".h\"\n\n".as_ptr() as *const [i8; 6],
                        )
                    };
                }
                {
                    rt::temp!(t_13, string);
                    rt::temp!(t_14, string);
                    File::BeginNamespace_string(
                        &raw mut (*streams).class_definition_cc,
                        {
                            string::ctor_0(t_13.p(), c"v8".as_ptr(), rt::zeroed!(allocator_i8));
                            t_13.live()
                        },
                        {
                            string::ctor_0(t_14.p(), c"internal".as_ptr(), rt::zeroed!(allocator_i8));
                            t_14.live()
                        },
                    );
                }
                op_shl_char_traits_i8_i8_ptr(
                    (&raw mut (*streams).class_definition_ccfile as *mut u8).add(16) as *mut ostream,
                    c"\n".as_ptr(),
                );
            }
        }
    }

    pub unsafe fn EndGeneratedFiles(this: *mut Self) {
        {
            let mut range_1 = rt::room!(vector_SourceId);
            SourceFileMap::AllSources(&raw mut range_1);
            let ___range2 = rt::guard(&raw mut range_1);
            for file in
                rt::values(vector_SourceId::begin(&raw mut range_1).__i_, vector_SourceId::end(&raw mut range_1).__i_)
            {
                let streams: *mut GlobalContext_PerFileStreams = GlobalContext::GeneratedPerFile(file);
                // Output ending of CSA .cc file.
                {
                    rt::temp!(t_1, string);
                    rt::temp!(t_2, string);
                    File::EndNamespace_string_ref(
                        &raw mut (*streams).csa_cc,
                        {
                            string::ctor_0(t_1.p(), c"v8".as_ptr(), rt::zeroed!(allocator_i8));
                            t_1.live()
                        },
                        {
                            string::ctor_0(t_2.p(), c"internal".as_ptr(), rt::zeroed!(allocator_i8));
                            t_2.live()
                        },
                    );
                }
                // Output ending of CSA .h file.
                {
                    let mut header_define = rt::room!(string);
                    {
                        rt::temp!(t_5, string);
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, string);
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            &raw mut header_define,
                            {
                                op_add_i8_char_traits_i8_allocator_i8_3740(
                                    t_3.p(),
                                    c"V8_GEN_TORQUE_GENERATED_".as_ptr(),
                                    {
                                        UnderlinifyPath(t_4.p(), {
                                            string::__Cr_ctor_string_ref_366d5(
                                                t_5.p(),
                                                SourceFileMap::PathFromV8Root(file),
                                            );
                                            t_5.live()
                                        });
                                        t_4.live()
                                    },
                                );
                                t_3.live()
                            },
                            c"_CSA_H_".as_ptr(),
                        );
                    }
                    let _header_define = rt::guard(&raw mut header_define);
                    {
                        rt::temp!(t_6, string);
                        rt::temp!(t_7, string);
                        File::EndNamespace_string_ref(
                            &raw mut (*streams).csa_header,
                            {
                                string::ctor_0(t_6.p(), c"v8".as_ptr(), rt::zeroed!(allocator_i8));
                                t_6.live()
                            },
                            {
                                string::ctor_0(t_7.p(), c"internal".as_ptr(), rt::zeroed!(allocator_i8));
                                t_7.live()
                            },
                        );
                    }
                    op_shl_char_traits_i8_i8_ptr(
                        (&raw mut (*streams).csa_headerfile as *mut u8).add(16) as *mut ostream,
                        c"\n".as_ptr(),
                    );
                    EmitKytheInlineMetadata(
                        (&raw mut (*streams).csa_headerfile as *mut u8).add(16) as *mut ostream,
                        &raw const (*streams).csa_header_rules,
                    );
                    File::EndIncludeGuard(&raw mut (*streams).csa_header, &raw const header_define);
                }
                // Output ending of class definition .cc file.
                {
                    rt::temp!(t_8, string);
                    rt::temp!(t_9, string);
                    File::EndNamespace_string_ref(
                        &raw mut (*streams).class_definition_cc,
                        {
                            string::ctor_0(t_8.p(), c"v8".as_ptr(), rt::zeroed!(allocator_i8));
                            t_8.live()
                        },
                        {
                            string::ctor_0(t_9.p(), c"internal".as_ptr(), rt::zeroed!(allocator_i8));
                            t_9.live()
                        },
                    );
                }
            }
        }
    }

    pub unsafe fn BeginDebugMacrosFile(this: *mut Self) {
        // TODO(torque-builer): Can use builder for debug_macros_*_
        let source: *mut ostream = (&raw mut (*this).debug_macros_cc_ as *mut u8).add(16) as *mut ostream;
        let header: *mut ostream = (&raw mut (*this).debug_macros_h_ as *mut u8).add(16) as *mut ostream;
        op_shl_char_traits_i8_i8_ptr(source, c"#include \"torque-generated/debug-macros.h\"\n\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(source, c"\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(
            source,
            c"// The following includes are here to provide some constants definitions.\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(source, c"#include \"src/objects/swiss-name-dictionary.h\"\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(source, c"#include \"src/objects/ordered-hash-table.h\"\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(source, c"#include \"src/objects/prototype-info.h\"\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(source, c"\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(source, c"#include \"src/torque/runtime-support.h\"\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(source, c"#include \"tools/debug_helper/debug-macro-shims.h\"\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(source, c"#include \"include/v8-internal.h\"\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(source, c"\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(source, c"namespace v8 {\n".as_ptr()),
                    c"namespace internal {\n".as_ptr(),
                ),
                c"namespace debug_helper_internal {\n".as_ptr(),
            ),
            c"\n".as_ptr(),
        );
        let kHeaderDefine: *const i8 = c"V8_GEN_TORQUE_GENERATED_DEBUG_MACROS_H_".as_ptr();
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(header, c"#ifndef ".as_ptr()), kHeaderDefine),
            c"\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(header, c"#define ".as_ptr()), kHeaderDefine),
            c"\n\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(header, c"#include \"tools/debug_helper/debug-helper-internal.h\"\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(header, c"#include \"src/numbers/integer-literal.h\"\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(header, c"\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(header, c"namespace v8 {\n".as_ptr()),
                    c"namespace internal {\n".as_ptr(),
                ),
                c"namespace debug_helper_internal {\n".as_ptr(),
            ),
            c"\n".as_ptr(),
        );
    }

    pub unsafe fn EndDebugMacrosFile(this: *mut Self) {
        // TODO(torque-builder): Can use builder for debug_macros_*_
        let source: *mut ostream = (&raw mut (*this).debug_macros_cc_ as *mut u8).add(16) as *mut ostream;
        let header: *mut ostream = (&raw mut (*this).debug_macros_h_ as *mut u8).add(16) as *mut ostream;
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(source, c"}  // namespace internal\n".as_ptr()),
                    c"}  // namespace v8\n".as_ptr(),
                ),
                c"}  // namespace debug_helper_internal\n".as_ptr(),
            ),
            c"\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(header, c"\n}  // namespace internal\n".as_ptr()),
                    c"}  // namespace v8\n".as_ptr(),
                ),
                c"}  // namespace debug_helper_internal\n".as_ptr(),
            ),
            c"\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(header, c"#endif  // V8_GEN_TORQUE_GENERATED_DEBUG_MACROS_H_\n".as_ptr());
    }
}

// A constexpr value that only C++ knows.
pub unsafe fn CppConstant(ret: *mut VisitResult, type_: *const Type, cpp: *const string) {
    {
        rt::temp!(t_1, string);
        VisitResult::ctor_Type_ptr_string_ref(ret, type_, {
            if GlobalContext::output_rust() {
                rt::ok!(RustBorder::Constant(t_1.p(), type_, cpp));
            } else {
                string::__Cr_ctor_string_ref_366d5(t_1.p(), cpp);
            }
            t_1.live()
        });
    }
}

// A constexpr string, for a literal in quotes, and back.
pub unsafe fn ConstexprString(ret: *mut string, quoted: *const string) {
    if GlobalContext::output_rust() {
        RustBorder::StringLiteral(ret, quoted);
    } else {
        string::__Cr_ctor_string_ref_366d5(ret, quoted);
    }
}

pub unsafe fn UnquoteConstexprString(ret: *mut string, value: *const string) {
    {
        rt::temp!(t_1, string);
        StringLiteralUnquote(ret, {
            if GlobalContext::output_rust() {
                RustBorder::QuotedString(t_1.p(), value);
            } else {
                string::__Cr_ctor_string_ref_366d5(t_1.p(), value);
            }
            t_1.live()
        });
    }
}

impl ImplementationVisitor {
    pub unsafe fn Visit_NamespaceConstant_ptr(this: *mut Self, mut decl: *mut NamespaceConstant) {
        rt::large!(signature, Signature);
        Signature::ctor_vector_Identifier_ptr(
            signature,
            &mut rt::scoped(vector_Identifier_ptr::new()).0,
            &mut rt::scoped(optional_string::__Cr_new_nullopt_t_8e6df(nullopt)).0,
            &mut rt::scoped(ParameterTypes { types: vector_const_Type_ptr::new(), var_args: false }).0,
            0,
            Value::type_(decl as *const Value),
            &mut rt::scoped(LabelDeclarationVector::new()).0,
            false,
        );
        let _signature = rt::guard(signature);
        let mut bindings_managers_scope = rt::room!(ImplementationVisitor_BindingsManagersScope);
        ImplementationVisitor_BindingsManagersScope::ctor(&raw mut bindings_managers_scope);
        let _bindings_managers_scope = rt::guard(&raw mut bindings_managers_scope);
        rt::large!(f, Function);
        rt::ok!(Self::GenerateFunction(
            f,
            this,
            std::ptr::null_mut::<Class>(),
            NamespaceConstant::external_name(decl),
            signature,
            &rt::scoped(vector_Identifier_ptr::new()).0,
            true,
            std::ptr::null_mut::<vector_string>()
        ));
        let _f = rt::guard(f);
        Function::PrintDeclaration(f, Self::csa_headerfile(this), Function::kAutomaticIndentation);
        {
            rt::large_temp!(t_1, __Cr_function_fn_43edc);
            rt::ok!(Function::PrintDefinition(
                f,
                Self::csa_ccfile(this),
                {
                    __Cr_function_fn_43edc::__Cr_ctor_Lambda_void_Lambda_647_d9457(
                        t_1.p(),
                        ImplementationVisitor_Visit_Lambda { this_: this, decl: &raw mut decl, signature },
                    );
                    t_1.live()
                },
                0
            ));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplementationVisitor_Visit_Lambda {
    pub this_: *mut ImplementationVisitor,
    pub decl: *mut *mut NamespaceConstant,
    pub signature: *mut Signature,
}

pub static Lambda_TYPE_INFO_a26dd: rt::Const<rt::TypeInfo> = rt::Const::new(rt::TypeInfo::new(
    c"ZN2v88internal6torque21ImplementationVisitor5VisitEPNS1_17NamespaceConstantEE3$_0",
));

impl ImplementationVisitor_Visit_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, stream: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(stream, c"  compiler::CodeAssembler ca_(state_);\n".as_ptr());
        {
            rt::temp!(t_2, Stack_const_Type_ptr);
            rt::large_temp!(t_1, CfgAssembler);
            optional_CfgAssembler::op_assign_CfgAssembler_0(&raw mut (*(*this).this_).assembler_, {
                CfgAssembler::ctor_Stack_const_Type_ptr(t_1.p(), {
                    *t_2.p() = Stack_const_Type_ptr::new();
                    t_2.live()
                });
                t_1.live()
            })
        };
        let mut expression_result = rt::room!(VisitResult);
        rt::ok!(ImplementationVisitor::Visit_Expression_ptr(
            &raw mut expression_result,
            (*this).this_,
            NamespaceConstant::body(*(*this).decl)
        ));
        let _expression_result = rt::guard(&raw mut expression_result);
        let mut return_result = rt::room!(VisitResult);
        {
            rt::temp!(t_3, VisitResult);
            rt::ok!(ImplementationVisitor::GenerateImplicitConvert(
                &raw mut return_result,
                (*this).this_,
                (*(*this).signature).return_type,
                {
                    VisitResult::torque_ctor_VisitResult_ref_dcf38(t_3.p(), &raw const expression_result);
                    t_3.live()
                }
            ));
        }
        let _return_result = rt::guard(&raw mut return_result);
        if GlobalContext::output_rust() {
            rt::ok!(RustGenerator::EmitConstant(
                ImplementationVisitor::rust_file((*this).this_),
                *(*this).decl,
                rt::ok!(CfgAssembler::Result_(ImplementationVisitor::assembler((*this).this_))),
                &raw const return_result
            ));
            optional_CfgAssembler::op_assign(&raw mut (*(*this).this_).assembler_, nullopt);
            return;
        }
        let mut csa_generator = rt::room!(CSAGenerator);
        CSAGenerator::ctor(
            &raw mut csa_generator,
            rt::ok!(CfgAssembler::Result_(ImplementationVisitor::assembler((*this).this_))),
            stream,
            optional_Kind::new(nullopt),
        );
        let _csa_generator = rt::guard(&raw mut csa_generator);
        let mut values: Stack_string = {
            rt::temp!(t_5, Stack_string);
            rt::temp!(t_4, optional_Stack_string);
            Stack_string::new_Stack_string_ref(optional_Stack_string::__Cr_op_deref_749ba({
                rt::ok!(CSAGenerator::EmitGraph(t_4.p(), &raw mut csa_generator, {
                    *t_5.p() = Stack_string::new();
                    t_5.live()
                }));
                t_4.live()
            }))
        };
        let _values = rt::guard(&raw mut values);
        optional_CfgAssembler::op_assign(&raw mut (*(*this).this_).assembler_, nullopt);
        op_shl_char_traits_i8_i8_ptr(stream, c"  return ".as_ptr());
        {
            rt::temp!(t_6, VisitResult);
            rt::ok!(CSAGenerator::EmitCSAValue(
                {
                    VisitResult::torque_ctor_VisitResult_ref_dcf38(t_6.p(), &raw const return_result);
                    t_6.live()
                },
                &raw const values,
                stream
            ));
        }
        op_shl_char_traits_i8_i8_ptr(stream, c";".as_ptr());
    }
}

impl ImplementationVisitor {
    pub unsafe fn Visit_TypeAlias_ptr(this: *mut Self, alias: *mut TypeAlias) {
        if TypeAlias::IsRedeclaration(alias) {
            return;
        }
        let class_type =
            ClassType::torque_DynamicCast_TypeBase_ptr_1698a(rt::ok!(TypeAlias::type_(alias)) as *const TypeBase);
        if !class_type.is_null() {
            if ClassType::IsExtern(class_type)
                && !Namespace::IsDefaultNamespace(AggregateType::nspace(class_type as *const AggregateType))
            {
                {
                    rt::temp!(t_1, MessageBuilder);
                    torque_Error_i8_array_ref_i8_array_ref_80_522a9(
                        t_1.p(),
                        c"extern classes are currently only supported in the default namespace".as_ptr()
                            as *const [i8; 69],
                    );
                    t_1.live()
                };
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplementationVisitor_MacroInliningScope {
    pub visitor_: *mut ImplementationVisitor,
    pub macro_: *const Macro,
}

impl rt::Destroy for ImplementationVisitor_MacroInliningScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImplementationVisitor_MacroInliningScope) {
        ImplementationVisitor_MacroInliningScope::dtor(this)
    }
}

impl ImplementationVisitor_MacroInliningScope {
    #[inline]
    pub unsafe fn new(visitor: *mut ImplementationVisitor, macro_: *const Macro) -> Self {
        let this = Self { visitor_: visitor, macro_ };
        if !unordered_set_const_Macro_ptr::insert(&raw mut (*this.visitor_).inlining_macros_, &raw const macro_).second
        {
            // Recursive macro expansion would just keep going until stack overflow.
            // To avoid crashes, throw an error immediately.
            {
                ReportError_i8_array_ref_Macro_ref(c"Recursive macro call to ".as_ptr() as *const [i8; 25], macro_);
                return rt::nothing();
            };
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_set_const_Macro_ptr::erase(&raw mut (*(*this).visitor_).inlining_macros_, &raw const (*this).macro_);
    }
}

impl ImplementationVisitor {
    pub unsafe fn InlineMacro(
        ret: *mut VisitResult,
        this: *mut Self,
        macro_: *mut Macro,
        this_reference: *mut optional_LocationReference,
        arguments: *const vector_VisitResult,
        label_blocks: *const vector_Block_ptr,
    ) {
        let _macro_inlining_scope = rt::scoped(rt::ok!(ImplementationVisitor_MacroInliningScope::new(this, macro_)));
        let mut current_scope = rt::room!(ContextualVariable_CurrentScope_Scope_ptr_Scope);
        ContextualVariable_CurrentScope_Scope_ptr_Scope::ctor_Macro_ptr_ref(&raw mut current_scope, macro_);
        let _current_scope = rt::guard(&raw mut current_scope);
        let mut bindings_managers_scope = rt::room!(ImplementationVisitor_BindingsManagersScope);
        ImplementationVisitor_BindingsManagersScope::ctor(&raw mut bindings_managers_scope);
        let _bindings_managers_scope = rt::guard(&raw mut bindings_managers_scope);
        let mut current_callable = rt::room!(ContextualVariable_CurrentCallable_Callable_ptr_Scope);
        ContextualVariable_CurrentCallable_Callable_ptr_Scope::ctor_Macro_ptr_ref(&raw mut current_callable, macro_);
        let _current_callable = rt::guard(&raw mut current_callable);
        let mut current_return_value = rt::room!(ContextualVariable_6175_Scope);
        ContextualVariable_6175_Scope::ctor(&raw mut current_return_value);
        let _current_return_value = rt::guard(&raw mut current_return_value);
        let signature: *const Signature = Callable::signature(macro_ as *const Callable);
        let return_type = (*Callable::signature(macro_ as *const Callable)).return_type;
        let can_return: bool = return_type != rt::ok!(TypeOracle::GetNeverType());
        let mut parameter_bindings = BlockBindings_LocalValue::new(ContextualVariable_6d75::Get());
        let _parameter_bindings = rt::guard(&raw mut parameter_bindings);
        let mut label_bindings = BlockBindings_LocalLabel::new(ContextualVariable_b6f4::Get());
        let _label_bindings = rt::guard(&raw mut label_bindings);
        // Bind the this for methods. Methods that modify a struct-type "this" must
        // only be called if the this is in a variable, in which case the
        // LocalValue is non-const. Otherwise, the LocalValue used for the parameter
        // binding is const, and thus read-only, which will cause errors if
        // modified, e.g. when called by a struct method that sets the structs
        // fields. This prevents using temporary struct values for anything other
        // than read operations.
        if optional_LocationReference::to_bool(this_reference) {
            {
                rt::temp!(t_1, string);
                rt::large_temp!(t_3, LocationReference);
                rt::large_temp!(t_2, LocalValue);
                rt::ok!(BlockBindings_LocalValue::Add(
                    &raw mut parameter_bindings,
                    {
                        string::ctor_0(t_1.p(), *kThisParameterName.p(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                    {
                        LocalValue::ctor_LocationReference(t_2.p(), {
                            LocationReference::torque_ctor_LocationReference_ref_27d21(
                                t_3.p(),
                                optional_LocationReference::op_deref(this_reference),
                            );
                            t_3.live()
                        });
                        t_2.live()
                    },
                    true
                ))
            };
        }
        let mut count: usize = 0;
        for arg in
            rt::each(vector_VisitResult::begin_const(arguments).__i_, vector_VisitResult::end_const(arguments).__i_)
        {
            if optional_LocationReference::to_bool(this_reference) && count == (*signature).implicit_count {
                count = count.wrapping_add(1);
            }
            let mark_as_used: bool = (*signature).implicit_count > count;
            let name =
                *vector_Identifier_ptr::op_index_const(Callable::parameter_names(macro_ as *const Callable), count)
                    as *const Identifier;
            count = count.wrapping_add(1);
            let binding: *mut Binding_LocalValue = {
                rt::temp!(t_6, VisitResult);
                rt::temp!(t_7, string);
                rt::large_temp!(t_5, LocationReference);
                rt::large_temp!(t_4, LocalValue);
                rt::ok!(BlockBindings_LocalValue::Add_Identifier_ptr(
                    &raw mut parameter_bindings,
                    name,
                    {
                        LocalValue::ctor_LocationReference(t_4.p(), {
                            LocationReference::Temporary(
                                t_5.p(),
                                {
                                    VisitResult::torque_ctor_VisitResult_ref_dcf38(t_6.p(), arg);
                                    t_6.live()
                                },
                                {
                                    op_add_i8_char_traits_i8_allocator_i8(
                                        t_7.p(),
                                        c"parameter ".as_ptr(),
                                        &raw const (*name).value,
                                    );
                                    t_7.live()
                                },
                            );
                            t_5.live()
                        });
                        t_4.live()
                    },
                    mark_as_used
                ))
            };
            if GlobalContext::collect_kythe_data() {
                KytheData::AddBindingDefinition_Binding_LocalValue_ptr(binding);
            }
        }
        let mut i: usize = 0;
        while i < LabelDeclarationVector::size(&raw const (*signature).labels) {
            let label_info: *const LabelDeclaration =
                LabelDeclarationVector::op_index(&raw const (*signature).labels, i);
            let binding: *mut Binding_LocalLabel = {
                rt::temp!(t_8, vector_const_Type_ptr);
                rt::temp!(t_9, LocalLabel);
                rt::ok!(BlockBindings_LocalLabel::Add(
                    &raw mut label_bindings,
                    (*label_info).name,
                    {
                        *t_9.p() = LocalLabel::new_Block_ptr(*vector_Block_ptr::op_index_const(label_blocks, i), {
                            vector_const_Type_ptr::ctor_vector_const_Type_ptr_ref(
                                t_8.p(),
                                &raw const (*label_info).types,
                            );
                            t_8.live()
                        });
                        t_9.live()
                    },
                    false
                ))
            };
            if GlobalContext::collect_kythe_data() {
                KytheData::AddBindingDefinition(binding);
            }
            i = i.wrapping_add(1);
        }
        let mut macro_end = std::ptr::null_mut::<Block>();
        let mut macro_end_binding = optional_Binding_LocalLabel::new();
        let _macro_end_binding = rt::guard(&raw mut macro_end_binding);
        if can_return {
            let mut stack = rt::room!(Stack_const_Type_ptr);
            Stack_const_Type_ptr::ctor(&raw mut stack, CfgAssembler::CurrentStack(Self::assembler(this)));
            let _stack = rt::guard(&raw mut stack);
            let mut lowered_return_types = rt::room!(vector_const_Type_ptr);
            rt::ok!(LowerType(&raw mut lowered_return_types, return_type));
            let _lowered_return_types = rt::guard(&raw mut lowered_return_types);
            Stack_const_Type_ptr::PushMany(&raw mut stack, &raw const lowered_return_types);
            if !((**(return_type as *const *const Type_vtable)).IsConstexpr)(return_type) {
                {
                    rt::temp!(t_10, VisitResult);
                    Self::SetReturnValue(this, {
                        VisitResult::ctor_Type_ptr_StackRange(
                            t_10.p(),
                            return_type,
                            Stack_const_Type_ptr::TopRange(
                                &raw const stack,
                                vector_const_Type_ptr::size(&raw const lowered_return_types),
                            ),
                        );
                        t_10.live()
                    });
                }
            }
            // The stack copy used to initialize the _macro_end block is only used
            // as a template for the actual gotos generated by return statements. It
            // doesn't correspond to any real return values, and thus shouldn't contain
            // top types, because these would pollute actual return value types that get
            // unioned with them for return statements, erroneously forcing them to top.
            let mut i = Stack_const_Type_ptr::begin(&raw mut stack);
            while i != Stack_const_Type_ptr::end(&raw mut stack) {
                if TypeBase::IsTopType(*i as *const TypeBase) {
                    *i = TopType::source_type(TopType::cast(*i as *const TypeBase));
                }
                i = i.add(1);
            }
            macro_end = CfgAssembler::NewBlock(
                Self::assembler(this),
                &mut rt::scoped(optional_Stack_const_Type_ptr::new_Stack_const_Type_ptr_0(&raw mut stack)).0,
                false,
            );
            {
                let mut t_12 = rt::room!([*const Type; 1]);
                rt::temp!(t_11, vector_const_Type_ptr);
                rt::temp!(t_13, LocalLabel);
                optional_Binding_LocalLabel::emplace_e7db(
                    &raw mut macro_end_binding,
                    &mut ContextualVariable_b6f4::Get(),
                    kMacroEndLabelName.p(),
                    {
                        *t_13.p() = LocalLabel::new_Block_ptr(macro_end, {
                            vector_const_Type_ptr::ctor_initializer_list_const_Type_ptr(
                                t_11.p(),
                                initializer_list_const_Type_ptr {
                                    __begin_: {
                                        t_12 = [return_type];
                                        &raw const t_12
                                    } as *const *const Type,
                                    __size_: 1,
                                },
                            );
                            t_11.live()
                        });
                        t_13.live()
                    },
                )
            };
        } else {
            {
                rt::temp!(t_14, VisitResult);
                Self::SetReturnValue(this, {
                    rt::ok!(VisitResult::NeverResult(t_14.p()));
                    t_14.live()
                });
            }
        }
        let result = rt::ok!(Self::Visit_Statement_ptr(
            this,
            *optional_Statement_ptr::__Cr_op_deref_4471d(&mut Callable::body(macro_ as *const Callable))
        ));
        if Type::IsNever(result) {
            if !Type::IsNever(return_type) && !Callable::HasReturns(macro_ as *const Callable) {
                rt::large!(s, stringstream);
                stringstream::ctor(s);
                let _s = rt::guard(s);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr((s as *mut u8).add(16) as *mut ostream, c"macro ".as_ptr()),
                        Callable::ReadableName(macro_ as *const Callable),
                    ),
                    c" that never returns must have return type never".as_ptr(),
                );
                {
                    rt::temp!(t_15, string);
                    {
                        ReportError_string({
                            stringstream::str__const(t_15.p(), s);
                            t_15.live()
                        });
                        return rt::nothing();
                    }
                }
            }
        } else if Type::IsNever(return_type) {
            rt::large!(s, stringstream);
            stringstream::ctor(s);
            let _s_2 = rt::guard(s);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr((s as *mut u8).add(16) as *mut ostream, c"macro ".as_ptr()),
                    Callable::ReadableName(macro_ as *const Callable),
                ),
                c" has implicit return at end of its declartion but return type never".as_ptr(),
            );
            {
                rt::temp!(t_16, string);
                {
                    ReportError_string({
                        stringstream::str__const(t_16.p(), s);
                        t_16.live()
                    });
                    return rt::nothing();
                }
            }
        } else if !Type::IsVoid((*Callable::signature(macro_ as *const Callable)).return_type) {
            rt::large!(s, stringstream);
            stringstream::ctor(s);
            let _s_3 = rt::guard(s);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr((s as *mut u8).add(16) as *mut ostream, c"macro ".as_ptr()),
                    Callable::ReadableName(macro_ as *const Callable),
                ),
                c" expects to return a value but doesn't on all paths".as_ptr(),
            );
            {
                rt::temp!(t_17, string);
                {
                    ReportError_string({
                        stringstream::str__const(t_17.p(), s);
                        t_17.live()
                    });
                    return rt::nothing();
                }
            }
        }
        if !Type::IsNever(result) {
            rt::ok!(CfgAssembler::Goto(Self::assembler(this), macro_end));
        }
        if Callable::HasReturns(macro_ as *const Callable) || !Type::IsNever(result) {
            CfgAssembler::Bind(Self::assembler(this), macro_end);
        }
        Self::GetAndClearReturnValue(ret, this);
    }

    pub unsafe fn VisitMacroCommon(this: *mut Self, macro_: *mut Macro) {
        let mut current_callable = rt::room!(ContextualVariable_CurrentCallable_Callable_ptr_Scope);
        ContextualVariable_CurrentCallable_Callable_ptr_Scope::ctor_Macro_ptr_ref(&raw mut current_callable, macro_);
        let _current_callable = rt::guard(&raw mut current_callable);
        let signature: *const Signature = Callable::signature(macro_ as *const Callable);
        let return_type = (*Callable::signature(macro_ as *const Callable)).return_type;
        let can_return: bool = return_type != rt::ok!(TypeOracle::GetNeverType());
        let has_return_value: bool = can_return && return_type != rt::ok!(TypeOracle::GetVoidType());
        rt::large!(f, Function);
        rt::ok!(Self::GenerateMacroFunctionDeclaration(f, this, macro_));
        let _f = rt::guard(f);
        Function::PrintDeclaration(f, Self::csa_headerfile(this), Function::kAutomaticIndentation);
        op_shl_char_traits_i8_i8_ptr(Self::csa_headerfile(this), c"\n".as_ptr());
        let mut csa_cc = rt::room!(File);
        File::ctor(&raw mut csa_cc, Self::csa_ccfile(this));
        let _csa_cc = rt::guard(&raw mut csa_cc);
        // Avoid multiple-definition errors since it is possible for multiple
        // generated -inl.inc files to all contain function definitions for the same
        // Torque macro.
        let mut include_guard = optional_IncludeGuardScope::new();
        let _include_guard = rt::guard(&raw mut include_guard);
        if (*this).output_type_ == output_type::kCCDebug {
            {
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_1, string);
                optional_IncludeGuardScope::emplace_File_ptr_string_0(&raw mut include_guard, &mut &raw mut csa_cc, {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                        t_1.p(),
                        {
                            string::ctor_0(t_2.p(), c"V8_INTERNAL_DEFINED_".as_ptr(), rt::zeroed!(allocator_i8));
                            t_2.live()
                        },
                        {
                            ((**(macro_ as *const *const Callable_vtable)).CCDebugName)(
                                t_3.p(),
                                macro_ as *const Callable,
                            );
                            t_3.live()
                        },
                    );
                    t_1.live()
                })
            };
        }
        Function::PrintBeginDefinition(f, Self::csa_ccfile(this), 0);
        if (*this).output_type_ == output_type::kCSA {
            op_shl_char_traits_i8_i8_ptr(Self::csa_ccfile(this), c"  compiler::CodeAssembler ca_(state_);\n".as_ptr());
            op_shl_char_traits_i8_i8_ptr(
                Self::csa_ccfile(this),
                c"  compiler::CodeAssembler::SourcePositionScope pos_scope(&ca_);\n".as_ptr(),
            );
        }
        let mut lowered_parameters = Stack_string::new();
        let _lowered_parameters = rt::guard(&raw mut lowered_parameters);
        let mut lowered_parameter_types = Stack_const_Type_ptr::new();
        let _lowered_parameter_types = rt::guard(&raw mut lowered_parameter_types);
        let mut arguments = vector_VisitResult::new();
        let _arguments = rt::guard(&raw mut arguments);
        rt::large!(this_reference, optional_LocationReference);
        optional_LocationReference::ctor(this_reference);
        let _this_reference = rt::guard(this_reference);
        let method = Method::DynamicCast(macro_ as *mut Declarable);
        if !method.is_null() {
            let this_type = Method::aggregate_type(method) as *const Type;
            {
                rt::temp!(t_5, string);
                rt::temp!(t_4, string);
                rt::ok!(Self::LowerParameter(
                    this,
                    this_type,
                    {
                        Self::ExternalParameterName(t_4.p(), this, {
                            string::ctor_0(t_5.p(), *kThisParameterName.p(), rt::zeroed!(allocator_i8));
                            t_5.live()
                        });
                        t_4.live()
                    },
                    &raw mut lowered_parameters
                ))
            };
            let range: StackRange = {
                rt::temp!(t_6, vector_const_Type_ptr);
                Stack_const_Type_ptr::PushMany(&raw mut lowered_parameter_types, {
                    rt::ok!(LowerType(t_6.p(), this_type));
                    t_6.live()
                })
            };
            let mut this_result = rt::room!(VisitResult);
            VisitResult::ctor_Type_ptr_StackRange(&raw mut this_result, this_type, range);
            let _this_result = rt::guard(&raw mut this_result);
            // For classes, mark 'this' as a temporary to prevent assignment to it.
            // Note that using a VariableAccess for non-class types is technically
            // incorrect because changes to the 'this' variable do not get reflected
            // to the caller. Therefore struct methods should always be inlined and a
            // C++ version should never be generated, since it would be incorrect.
            // However, in order to be able to type- and semantics-check even unused
            // struct methods, set the this_reference to be the local variable copy of
            // the passed-in this, which allows the visitor to at least find and report
            // errors.
            {
                rt::temp!(t_8, VisitResult);
                rt::temp!(t_9, string);
                rt::temp!(t_10, VisitResult);
                rt::large_temp!(t_7, LocationReference);
                optional_LocationReference::op_assign_LocationReference_0(this_reference, {
                    if TypeBase::IsClassType(this_type as *const TypeBase) {
                        LocationReference::Temporary(
                            t_7.p(),
                            {
                                VisitResult::torque_ctor_VisitResult_ref_dcf38(t_8.p(), &raw const this_result);
                                t_8.live()
                            },
                            {
                                string::ctor_0(t_9.p(), c"this parameter".as_ptr(), rt::zeroed!(allocator_i8));
                                t_9.live()
                            },
                        );
                    } else {
                        LocationReference::VariableAccess(
                            t_7.p(),
                            {
                                VisitResult::torque_ctor_VisitResult_ref_dcf38(t_10.p(), &raw const this_result);
                                t_10.live()
                            },
                            optional_Binding_LocalValue_ptr::new_nullopt_t(nullopt),
                        );
                    }
                    t_7.live()
                })
            };
        }
        let mut i: usize = 0;
        while i < vector_Identifier_ptr::size(
            &raw const (*Callable::signature(macro_ as *const Callable)).parameter_names,
        ) {
            'next: {
                if optional_LocationReference::to_bool(this_reference)
                    && i == (*Callable::signature(macro_ as *const Callable)).implicit_count
                {
                    break 'next;
                }
                let name: *const string = &raw const (**vector_Identifier_ptr::op_index_const(
                    Callable::parameter_names(macro_ as *const Callable),
                    i,
                ))
                .value;
                let mut external_name = rt::room!(string);
                Self::ExternalParameterName(&raw mut external_name, this, name);
                let _external_name = rt::guard(&raw mut external_name);
                let type_ = *vector_const_Type_ptr::op_index_const(
                    Signature::types(Callable::signature(macro_ as *const Callable)),
                    i,
                );
                if ((**(type_ as *const *const Type_vtable)).IsConstexpr)(type_) {
                    {
                        rt::temp!(t_11, VisitResult);
                        vector_VisitResult::__Cr_push_back_VisitResult_ref_49d48(&raw mut arguments, {
                            VisitResult::ctor_Type_ptr_string_ref(t_11.p(), type_, &raw const external_name);
                            t_11.live()
                        });
                    }
                } else {
                    rt::ok!(Self::LowerParameter(this, type_, &raw const external_name, &raw mut lowered_parameters));
                    let range: StackRange = {
                        rt::temp!(t_12, vector_const_Type_ptr);
                        Stack_const_Type_ptr::PushMany(&raw mut lowered_parameter_types, {
                            rt::ok!(LowerType(t_12.p(), type_));
                            t_12.live()
                        })
                    };
                    {
                        rt::temp!(t_13, VisitResult);
                        vector_VisitResult::__Cr_push_back_VisitResult_ref_49d48(&raw mut arguments, {
                            VisitResult::ctor_Type_ptr_StackRange(t_13.p(), type_, range);
                            t_13.live()
                        });
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        {
            rt::temp!(t_15, Stack_const_Type_ptr);
            rt::large_temp!(t_14, CfgAssembler);
            optional_CfgAssembler::op_assign_CfgAssembler_0(&raw mut (*this).assembler_, {
                CfgAssembler::ctor_Stack_const_Type_ptr(t_14.p(), {
                    Stack_const_Type_ptr::ctor(t_15.p(), &raw const lowered_parameter_types);
                    t_15.live()
                });
                t_14.live()
            })
        };
        let mut label_blocks = vector_Block_ptr::new();
        let _label_blocks = rt::guard(&raw mut label_blocks);
        for label_info in rt::each(
            LabelDeclarationVector::begin(&raw const (*signature).labels).__i_,
            LabelDeclarationVector::end_const(&raw const (*signature).labels).__i_,
        ) {
            let mut label_input_stack = Stack_const_Type_ptr::new();
            let _label_input_stack = rt::guard(&raw mut label_input_stack);
            for type_ in rt::values(
                vector_const_Type_ptr::begin_const(&raw const (*label_info).types).__i_,
                vector_const_Type_ptr::end_const(&raw const (*label_info).types).__i_,
            ) {
                {
                    rt::temp!(t_16, vector_const_Type_ptr);
                    Stack_const_Type_ptr::PushMany(&raw mut label_input_stack, {
                        rt::ok!(LowerType(t_16.p(), type_));
                        t_16.live()
                    })
                };
            }
            let block = CfgAssembler::NewBlock(
                Self::assembler(this),
                &mut rt::scoped(optional_Stack_const_Type_ptr::new_Stack_const_Type_ptr_0(&raw mut label_input_stack))
                    .0,
                false,
            );
            vector_Block_ptr::__Cr_push_back_Block_ptr_ref_8fe4b(&raw mut label_blocks, &raw const block);
        }
        let mut return_value = rt::room!(VisitResult);
        {
            rt::large_temp!(t_17, optional_LocationReference);
            rt::ok!(Self::InlineMacro(
                &raw mut return_value,
                this,
                macro_,
                {
                    optional_LocationReference::__Cr_ctor_optional_LocationReference_ref_6d47f(
                        t_17.p(),
                        this_reference,
                    );
                    t_17.live()
                },
                &raw const arguments,
                &raw const label_blocks
            ));
        }
        let _return_value = rt::guard(&raw mut return_value);
        let end = CfgAssembler::NewBlock(
            Self::assembler(this),
            &mut rt::scoped(optional_Stack_const_Type_ptr::new(nullopt)).0,
            false,
        );
        if return_type != rt::ok!(TypeOracle::GetNeverType()) {
            rt::ok!(CfgAssembler::Goto(Self::assembler(this), end));
        }
        let mut i: usize = 0;
        while i < vector_Block_ptr::size(&raw const label_blocks) {
            {
                let label_block = *vector_Block_ptr::op_index(&raw mut label_blocks, i);
                let label_info: *const LabelDeclaration =
                    LabelDeclarationVector::op_index(&raw const (*signature).labels, i);
                CfgAssembler::Bind(Self::assembler(this), label_block);
                let mut label_parameter_variables = vector_string::__Cr_new_47bef();
                let _label_parameter_variables = rt::guard(&raw mut label_parameter_variables);
                let mut j: usize = 0;
                while j < vector_const_Type_ptr::size(&raw const (*label_info).types) {
                    {
                        rt::temp!(t_18, string);
                        rt::ok!(Self::LowerLabelParameter(
                            this,
                            *vector_const_Type_ptr::op_index_const(&raw const (*label_info).types, j),
                            {
                                Self::ExternalLabelParameterName(
                                    t_18.p(),
                                    this,
                                    &raw const (*(*label_info).name).value,
                                    j,
                                );
                                t_18.live()
                            },
                            &raw mut label_parameter_variables
                        ));
                    }
                    j = j.wrapping_add(1);
                }
                {
                    rt::temp!(t_20, string);
                    rt::temp!(t_21, vector_string);
                    rt::temp!(t_19, GotoExternalInstruction);
                    rt::temp!(t_22, Instruction);
                    rt::ok!(CfgAssembler::Emit(Self::assembler(this), {
                        *t_22.p() = Instruction::new_GotoExternalInstruction({
                            GotoExternalInstruction::ctor_string(
                                t_19.p(),
                                {
                                    Self::ExternalLabelName(t_20.p(), this, &raw const (*(*label_info).name).value);
                                    t_20.live()
                                },
                                {
                                    *t_21.p() = vector_string::__Cr_new_vector_string_ref_06d32(
                                        &raw mut label_parameter_variables,
                                    );
                                    t_21.live()
                                },
                            );
                            t_19.live()
                        });
                        t_22.live()
                    }));
                }
            }
            i = i.wrapping_add(1);
        }
        if return_type != rt::ok!(TypeOracle::GetNeverType()) {
            CfgAssembler::Bind(Self::assembler(this), end);
        }
        if GlobalContext::output_rust() {
            rt::ok!(RustGenerator::EmitMacro(
                Self::rust_file(this),
                macro_,
                rt::ok!(CfgAssembler::Result_(Self::assembler(this))),
                &raw const lowered_parameters,
                if has_return_value { &raw mut return_value } else { std::ptr::null_mut::<VisitResult>() }
            ));
            optional_CfgAssembler::op_assign(&raw mut (*this).assembler_, nullopt);
            return;
        }
        let mut values = optional_Stack_string::new();
        let _values = rt::guard(&raw mut values);
        if (*this).output_type_ == output_type::kCCDebug {
            let mut cc_generator = rt::room!(CCGenerator);
            CCGenerator::ctor(
                &raw mut cc_generator,
                rt::ok!(CfgAssembler::Result_(Self::assembler(this))),
                Self::csa_ccfile(this),
                true,
            );
            let _cc_generator = rt::guard(&raw mut cc_generator);
            {
                rt::temp!(t_24, Stack_string);
                rt::temp!(t_23, optional_Stack_string);
                optional_Stack_string::op_assign(&raw mut values, {
                    rt::ok!(CCGenerator::EmitGraph(t_23.p(), &raw mut cc_generator, {
                        Stack_string::ctor(t_24.p(), &raw const lowered_parameters);
                        t_24.live()
                    }));
                    t_23.live()
                })
            };
        } else {
            let mut csa_generator = rt::room!(CSAGenerator);
            CSAGenerator::ctor(
                &raw mut csa_generator,
                rt::ok!(CfgAssembler::Result_(Self::assembler(this))),
                Self::csa_ccfile(this),
                optional_Kind::new(nullopt),
            );
            let _csa_generator = rt::guard(&raw mut csa_generator);
            {
                rt::temp!(t_26, Stack_string);
                rt::temp!(t_25, optional_Stack_string);
                optional_Stack_string::op_assign(&raw mut values, {
                    rt::ok!(CSAGenerator::EmitGraph(t_25.p(), &raw mut csa_generator, {
                        Stack_string::ctor(t_26.p(), &raw const lowered_parameters);
                        t_26.live()
                    }));
                    t_25.live()
                })
            };
        }
        optional_CfgAssembler::op_assign(&raw mut (*this).assembler_, nullopt);
        if has_return_value {
            op_shl_char_traits_i8_i8_ptr(Self::csa_ccfile(this), c"  return ".as_ptr());
            if (*this).output_type_ == output_type::kCCDebug {
                op_shl_char_traits_i8_i8_ptr(Self::csa_ccfile(this), c"{d::MemoryAccessResult::kOk, ".as_ptr());
                {
                    rt::temp!(t_27, VisitResult);
                    rt::ok!(CCGenerator::EmitCCValue(
                        {
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(t_27.p(), &raw const return_value);
                            t_27.live()
                        },
                        optional_Stack_string::__Cr_op_deref_d05dc(&raw mut values),
                        Self::csa_ccfile(this)
                    ));
                }
                op_shl_char_traits_i8_i8_ptr(Self::csa_ccfile(this), c"}".as_ptr());
            } else {
                {
                    rt::temp!(t_28, VisitResult);
                    rt::ok!(CSAGenerator::EmitCSAValue(
                        {
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(t_28.p(), &raw const return_value);
                            t_28.live()
                        },
                        optional_Stack_string::__Cr_op_deref_d05dc(&raw mut values),
                        Self::csa_ccfile(this)
                    ));
                }
            }
            op_shl_char_traits_i8_i8_ptr(Self::csa_ccfile(this), c";\n".as_ptr());
        }
        Function::PrintEndDefinition(f, Self::csa_ccfile(this), 0);
        __optional_destruct_base_IncludeGuardScope_0::reset(&raw mut include_guard.base.base.base.base.base.base);
    }

    pub unsafe fn Visit_TorqueMacro_ptr(this: *mut Self, macro_: *mut TorqueMacro) {
        rt::ok!(Self::VisitMacroCommon(this, macro_ as *mut Macro));
    }

    pub unsafe fn Visit(this: *mut Self, method: *mut Method) {
        rt::ok!(Self::VisitMacroCommon(this, method as *mut Macro));
    }
}

pub unsafe fn AddParameter(
    ret: *mut string,
    i: usize,
    builtin: *mut Builtin,
    parameters: *mut Stack_string,
    parameter_types: *mut Stack_const_Type_ptr,
    parameter_bindings: *mut BlockBindings_LocalValue,
    mark_as_used: bool,
) {
    let name = *vector_Identifier_ptr::op_index_const(
        &raw const (*Callable::signature(builtin as *const Callable)).parameter_names,
        i,
    ) as *const Identifier;
    let type_ =
        *vector_const_Type_ptr::op_index_const(Signature::types(Callable::signature(builtin as *const Callable)), i);
    {
        rt::temp!(t_1, string);
        op_add_i8_char_traits_i8_allocator_i8_3740(ret, c"parameter".as_ptr(), {
            to_string_usize(t_1.p(), i);
            t_1.live()
        });
    }
    let _external_name = rt::guard(ret);
    {
        rt::temp!(t_2, string);
        Stack_string::Push(parameters, {
            string::__Cr_ctor_string_ref_366d5(t_2.p(), ret);
            t_2.live()
        });
    }
    let range: StackRange = {
        rt::temp!(t_3, vector_const_Type_ptr);
        Stack_const_Type_ptr::PushMany(parameter_types, {
            rt::ok!(LowerType(t_3.p(), type_));
            t_3.live()
        })
    };
    let binding: *mut Binding_LocalValue = {
        rt::temp!(t_6, VisitResult);
        rt::temp!(t_7, string);
        rt::large_temp!(t_5, LocationReference);
        rt::large_temp!(t_4, LocalValue);
        rt::ok!(BlockBindings_LocalValue::Add_Identifier_ptr(
            parameter_bindings,
            name,
            {
                LocalValue::ctor_LocationReference(t_4.p(), {
                    LocationReference::Temporary(
                        t_5.p(),
                        {
                            VisitResult::ctor_Type_ptr_StackRange(t_6.p(), type_, range);
                            t_6.live()
                        },
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_7.p(),
                                c"parameter ".as_ptr(),
                                &raw const (*name).value,
                            );
                            t_7.live()
                        },
                    );
                    t_5.live()
                });
                t_4.live()
            },
            mark_as_used
        ))
    };
    if GlobalContext::collect_kythe_data() {
        KytheData::AddBindingDefinition_Binding_LocalValue_ptr(binding);
    }
    _external_name.forget();
}

impl ImplementationVisitor {
    pub unsafe fn Visit_Builtin_ptr(this: *mut Self, builtin: *mut Builtin) {
        if Callable::IsExternal(builtin as *const Callable) {
            return;
        }
        let mut current_scope = rt::room!(ContextualVariable_CurrentScope_Scope_ptr_Scope);
        ContextualVariable_CurrentScope_Scope_ptr_Scope::ctor_Builtin_ptr_ref(&raw mut current_scope, builtin);
        let _current_scope = rt::guard(&raw mut current_scope);
        let mut current_callable = rt::room!(ContextualVariable_CurrentCallable_Callable_ptr_Scope);
        ContextualVariable_CurrentCallable_Callable_ptr_Scope::ctor_Builtin_ptr_ref(&raw mut current_callable, builtin);
        let _current_callable = rt::guard(&raw mut current_callable);
        let mut current_return_value = rt::room!(ContextualVariable_6175_Scope);
        ContextualVariable_6175_Scope::ctor(&raw mut current_return_value);
        let _current_return_value = rt::guard(&raw mut current_return_value);
        let name: *const string = Callable::ExternalName(builtin as *const Callable);
        let signature: *const Signature = Callable::signature(builtin as *const Callable);
        op_shl_char_traits_i8_i8_ptr(Self::csa_ccfile(this), c"TF_BUILTIN(".as_ptr());
        let begin = ostream::tellp(Self::csa_ccfile(this)).__Cr_to_i64_const_f5533() as usize;
        op_shl_i8_char_traits_i8_allocator_i8(Self::csa_ccfile(this), name);
        let end = ostream::tellp(Self::csa_ccfile(this)).__Cr_to_i64_const_f5533() as usize;
        if GlobalContext::has_kythe_inline_metadata() && ContextualVariable_5d6f::HasScope() {
            let ident_pos = Declarable::IdentifierPosition(builtin as *const Declarable);
            let streams = *ContextualVariable_5d6f::Get();
            if !streams.is_null() && SourcePosition::IsValid(&raw const ident_pos) {
                {
                    rt::temp!(t_2, string);
                    rt::temp!(t_1, GlobalContext_KytheInlineMetadata);
                    vector_KytheInlineMetadata::push_back(&raw mut (*streams).csa_cc_rules, {
                        GlobalContext_KytheInlineMetadata::CallAnchor(
                            t_1.p(),
                            begin,
                            end,
                            ident_pos.start.offset as usize,
                            ident_pos.end.offset as usize,
                            {
                                KytheSourceFilePath(t_2.p(), ident_pos.source);
                                t_2.live()
                            },
                        );
                        t_1.live()
                    });
                }
            }
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(Self::csa_ccfile(this), c", CodeStubAssembler) {\n".as_ptr()),
                c"  compiler::CodeAssemblerState* state_ = state();".as_ptr(),
            ),
            c"  compiler::CodeAssembler ca_(state());\n".as_ptr(),
        );
        let mut parameter_types = Stack_const_Type_ptr::new();
        let _parameter_types = rt::guard(&raw mut parameter_types);
        let mut parameters = Stack_string::new();
        let _parameters = rt::guard(&raw mut parameters);
        let mut bindings_managers_scope = rt::room!(ImplementationVisitor_BindingsManagersScope);
        ImplementationVisitor_BindingsManagersScope::ctor(&raw mut bindings_managers_scope);
        let _bindings_managers_scope = rt::guard(&raw mut bindings_managers_scope);
        let mut parameter_bindings = BlockBindings_LocalValue::new(ContextualVariable_6d75::Get());
        let _parameter_bindings = rt::guard(&raw mut parameter_bindings);
        if Builtin::IsVarArgsJavaScript(builtin) || Builtin::IsFixedArgsJavaScript(builtin) {
            if Builtin::IsVarArgsJavaScript(builtin) {
                if Signature::ExplicitCount(signature) > 0 {
                    {
                        rt::temp!(t_3, MessageBuilder);
                        MessageBuilder::Position(
                            {
                                torque_Error_i8_array_ref_i8_array_ref_80_fe044(
                                    t_3.p(),
                                    c"Cannot mix explicit parameters with varargs.".as_ptr() as *const [i8; 45],
                                );
                                t_3.live()
                            },
                            (**vector_Identifier_ptr::op_index_const(
                                &raw const (*signature).parameter_names,
                                (*signature).implicit_count,
                            ))
                            .base
                            .pos,
                        )
                    };
                }
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        Self::csa_ccfile(this),
                        c"  TNode<Word32T> argc = UncheckedParameter<Word32T>(".as_ptr(),
                    ),
                    c"Descriptor::kJSActualArgumentsCount);\n".as_ptr(),
                );
                op_shl_char_traits_i8_i8_ptr(
                    Self::csa_ccfile(this),
                    c"  TNode<IntPtrT> arguments_length(ChangeInt32ToIntPtr(UncheckedCast<Int32T>(argc)));\n".as_ptr(),
                );
                op_shl_char_traits_i8_i8_ptr(
                    Self::csa_ccfile(this),
                    c"  TNode<RawPtrT> arguments_frame = UncheckedCast<RawPtrT>(LoadFramePointer());\n".as_ptr(),
                );
                op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(Self::csa_ccfile(this), c"  TorqueStructArguments torque_arguments(GetFrameArguments(arguments_frame, arguments_length, FrameArgumentsArgcType::kCountIncludesReceiver".as_ptr()), c"));\n".as_ptr());
                op_shl_char_traits_i8_i8_ptr(
                    Self::csa_ccfile(this),
                    c"  CodeStubArguments arguments(this, torque_arguments);\n".as_ptr(),
                );
                {
                    rt::temp!(t_4, string);
                    Stack_string::Push(&raw mut parameters, {
                        string::ctor_0(t_4.p(), c"torque_arguments.frame".as_ptr(), rt::zeroed!(allocator_i8));
                        t_4.live()
                    });
                }
                {
                    rt::temp!(t_5, string);
                    Stack_string::Push(&raw mut parameters, {
                        string::ctor_0(t_5.p(), c"torque_arguments.base".as_ptr(), rt::zeroed!(allocator_i8));
                        t_5.live()
                    });
                }
                {
                    rt::temp!(t_6, string);
                    Stack_string::Push(&raw mut parameters, {
                        string::ctor_0(t_6.p(), c"torque_arguments.length".as_ptr(), rt::zeroed!(allocator_i8));
                        t_6.live()
                    });
                }
                {
                    rt::temp!(t_7, string);
                    Stack_string::Push(&raw mut parameters, {
                        string::ctor_0(t_7.p(), c"torque_arguments.actual_count".as_ptr(), rt::zeroed!(allocator_i8));
                        t_7.live()
                    });
                }
                let arguments_type = rt::ok!(TypeOracle::GetArgumentsType());
                let range: StackRange = {
                    rt::temp!(t_8, vector_const_Type_ptr);
                    Stack_const_Type_ptr::PushMany(&raw mut parameter_types, {
                        rt::ok!(LowerType(t_8.p(), arguments_type));
                        t_8.live()
                    })
                };
                {
                    rt::temp!(t_9, string);
                    rt::temp!(t_12, VisitResult);
                    rt::temp!(t_13, string);
                    rt::large_temp!(t_11, LocationReference);
                    rt::large_temp!(t_10, LocalValue);
                    rt::ok!(BlockBindings_LocalValue::Add(
                        &raw mut parameter_bindings,
                        {
                            string::__Cr_ctor_string_ref_366d5(
                                t_9.p(),
                                optional_string::__Cr_op_deref_const_e516a(&raw const (*signature).arguments_variable),
                            );
                            t_9.live()
                        },
                        {
                            LocalValue::ctor_LocationReference(t_10.p(), {
                                LocationReference::Temporary(
                                    t_11.p(),
                                    {
                                        VisitResult::ctor_Type_ptr_StackRange(t_12.p(), arguments_type, range);
                                        t_12.live()
                                    },
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8(
                                            t_13.p(),
                                            c"parameter ".as_ptr(),
                                            optional_string::__Cr_op_deref_const_e516a(
                                                &raw const (*signature).arguments_variable,
                                            ),
                                        );
                                        t_13.live()
                                    },
                                );
                                t_11.live()
                            });
                            t_10.live()
                        },
                        true
                    ))
                };
            }
            let mut i: usize = 0;
            while i < (*signature).implicit_count {
                {
                    let param_name: *const string = &raw const (**vector_Identifier_ptr::op_index_const(
                        &raw const (*signature).parameter_names,
                        i,
                    ))
                    .value;
                    let param_pos =
                        (**vector_Identifier_ptr::op_index_const(&raw const (*signature).parameter_names, i)).base.pos;
                    let mut generated_name = rt::room!(string);
                    rt::ok!(AddParameter(
                        &raw mut generated_name,
                        i,
                        builtin,
                        &raw mut parameters,
                        &raw mut parameter_types,
                        &raw mut parameter_bindings,
                        true
                    ));
                    let _generated_name = rt::guard(&raw mut generated_name);
                    let actual_type =
                        *vector_const_Type_ptr::op_index_const(&raw const (*signature).parameter_types.types, i);
                    let mut expected_types = vector_const_Type_ptr::new();
                    let _expected_types = rt::guard(&raw mut expected_types);
                    if op_eq_i8_char_traits_i8_allocator_i8(param_name, c"context".as_ptr()) {
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        Self::csa_ccfile(this),
                                        c"  TNode<NativeContext> ".as_ptr(),
                                    ),
                                    &raw const generated_name,
                                ),
                                c" = UncheckedParameter<NativeContext>(".as_ptr(),
                            ),
                            c"Descriptor::kContext);\n".as_ptr(),
                        );
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(Self::csa_ccfile(this), c"  USE(".as_ptr()),
                                &raw const generated_name,
                            ),
                            c");\n".as_ptr(),
                        );
                        vector_const_Type_ptr::op_assign_initializer_list_const_Type_ptr(
                            &raw mut expected_types,
                            initializer_list_const_Type_ptr {
                                __begin_: &[
                                    rt::ok!(TypeOracle::GetNativeContextType()),
                                    rt::ok!(TypeOracle::GetContextType()),
                                ] as *const [*const Type; 2]
                                    as *const *const Type,
                                __size_: 2,
                            },
                        );
                    } else if op_eq_i8_char_traits_i8_allocator_i8(param_name, c"receiver".as_ptr()) {
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            Self::csa_ccfile(this),
                                            c"  TNode<JSAny> ".as_ptr(),
                                        ),
                                        &raw const generated_name,
                                    ),
                                    c" = ".as_ptr(),
                                ),
                                if Builtin::IsVarArgsJavaScript(builtin) {
                                    c"arguments.GetReceiver()".as_ptr()
                                } else {
                                    c"UncheckedParameter<JSAny>(Descriptor::kReceiver)".as_ptr()
                                },
                            ),
                            c";\n".as_ptr(),
                        );
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(Self::csa_ccfile(this), c"  USE(".as_ptr()),
                                &raw const generated_name,
                            ),
                            c");\n".as_ptr(),
                        );
                        vector_const_Type_ptr::op_assign_initializer_list_const_Type_ptr(
                            &raw mut expected_types,
                            initializer_list_const_Type_ptr {
                                __begin_: &[rt::ok!(TypeOracle::GetJSAnyType())] as *const [*const Type; 1]
                                    as *const *const Type,
                                __size_: 1,
                            },
                        );
                    } else if op_eq_i8_char_traits_i8_allocator_i8(param_name, c"newTarget".as_ptr()) {
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(Self::csa_ccfile(this), c"  TNode<JSAny> ".as_ptr()),
                                    &raw const generated_name,
                                ),
                                c" = UncheckedParameter<JSAny>(".as_ptr(),
                            ),
                            c"Descriptor::kJSNewTarget);\n".as_ptr(),
                        );
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(Self::csa_ccfile(this), c"  USE(".as_ptr()),
                                &raw const generated_name,
                            ),
                            c");\n".as_ptr(),
                        );
                        vector_const_Type_ptr::op_assign_initializer_list_const_Type_ptr(
                            &raw mut expected_types,
                            initializer_list_const_Type_ptr {
                                __begin_: &[rt::ok!(TypeOracle::GetJSAnyType())] as *const [*const Type; 1]
                                    as *const *const Type,
                                __size_: 1,
                            },
                        );
                    } else if op_eq_i8_char_traits_i8_allocator_i8(param_name, c"target".as_ptr()) {
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        Self::csa_ccfile(this),
                                        c"  TNode<JSFunction> ".as_ptr(),
                                    ),
                                    &raw const generated_name,
                                ),
                                c" = UncheckedParameter<JSFunction>(".as_ptr(),
                            ),
                            c"Descriptor::kJSTarget);\n".as_ptr(),
                        );
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(Self::csa_ccfile(this), c"  USE(".as_ptr()),
                                &raw const generated_name,
                            ),
                            c");\n".as_ptr(),
                        );
                        vector_const_Type_ptr::op_assign_initializer_list_const_Type_ptr(
                            &raw mut expected_types,
                            initializer_list_const_Type_ptr {
                                __begin_: &[rt::ok!(TypeOracle::GetJSFunctionType())] as *const [*const Type; 1]
                                    as *const *const Type,
                                __size_: 1,
                            },
                        );
                    } else {
                        {
                            rt::temp!(t_14, MessageBuilder);
                            MessageBuilder::Position(
                                {
                                    Error_i8_array_ref_dea4(t_14.p(), c"Unexpected implicit parameter \"".as_ptr() as *const [i8; 32], param_name, c"\" for JavaScript calling convention, expected \"context\", \"receiver\", \"target\", or \"newTarget\"".as_ptr() as *const [i8; 94]);
                                    t_14.live()
                                },
                                param_pos,
                            )
                        };
                        vector_const_Type_ptr::op_assign_initializer_list_const_Type_ptr(
                            &raw mut expected_types,
                            initializer_list_const_Type_ptr {
                                __begin_: &[actual_type] as *const [*const Type; 1] as *const *const Type,
                                __size_: 1,
                            },
                        );
                    }
                    if op_eq___wrap_iter_Type_ptr_ptr_ref(
                        find_7944(
                            vector_const_Type_ptr::begin(&raw mut expected_types),
                            vector_const_Type_ptr::end(&raw mut expected_types),
                            &raw const actual_type,
                        ),
                        vector_const_Type_ptr::end(&raw mut expected_types),
                    ) {
                        {
                            rt::temp!(t_16, string);
                            let mut t_17 = rt::room!(ListPrintAdaptor_vector_const_Type_ptr_Lambda);
                            rt::temp!(t_15, MessageBuilder);
                            MessageBuilder::Position(
                                {
                                    rt::ok!(Error_i8_array_ref_6b3f(
                                        t_15.p(),
                                        c"According to JavaScript calling convention, expected parameter ".as_ptr()
                                            as *const [i8; 64],
                                        param_name,
                                        c" to have type ".as_ptr() as *const [i8; 15],
                                        {
                                            t_17 = PrintList_vector_const_Type_ptr(&raw const expected_types, {
                                                string::ctor_0(t_16.p(), c" or ".as_ptr(), rt::zeroed!(allocator_i8));
                                                t_16.live()
                                            });
                                            &raw mut t_17
                                        },
                                        c" but found type ".as_ptr() as *const [i8; 17],
                                        actual_type
                                    ));
                                    t_15.live()
                                },
                                param_pos,
                            )
                        };
                    }
                }
                i = i.wrapping_add(1);
            }
            let mut i = (*signature).implicit_count;
            while i < vector_Identifier_ptr::size(&raw const (*signature).parameter_names) {
                {
                    let parameter_name: *const string = &raw const (**vector_Identifier_ptr::op_index_const(
                        &raw const (*signature).parameter_names,
                        i,
                    ))
                    .value;
                    let type_ = *vector_const_Type_ptr::op_index_const(Signature::types(signature), i);
                    let mark_as_used: bool = (*signature).implicit_count > i;
                    let mut var = rt::room!(string);
                    rt::ok!(AddParameter(
                        &raw mut var,
                        i,
                        builtin,
                        &raw mut parameters,
                        &raw mut parameter_types,
                        &raw mut parameter_bindings,
                        mark_as_used
                    ));
                    let _var = rt::guard(&raw mut var);
                    {
                        rt::temp!(t_18, string);
                        rt::temp!(t_19, string);
                        rt::temp!(t_20, string);
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_i8_char_traits_i8_allocator_i8(
                                                    op_shl_char_traits_i8_i8_ptr(
                                                        op_shl_i8_char_traits_i8_allocator_i8(
                                                            op_shl_char_traits_i8_i8_ptr(
                                                                Self::csa_ccfile(this),
                                                                c"  ".as_ptr(),
                                                            ),
                                                            {
                                                                rt::ok!(Type::GetGeneratedTypeName(t_18.p(), type_));
                                                                t_18.live()
                                                            },
                                                        ),
                                                        c" ".as_ptr(),
                                                    ),
                                                    &raw const var,
                                                ),
                                                c" = ".as_ptr(),
                                            ),
                                            c"UncheckedParameter<".as_ptr(),
                                        ),
                                        {
                                            rt::ok!(Type::GetGeneratedTNodeTypeName(t_19.p(), type_));
                                            t_19.live()
                                        },
                                    ),
                                    c">(Descriptor::k".as_ptr(),
                                ),
                                {
                                    CamelifyString(t_20.p(), parameter_name);
                                    t_20.live()
                                },
                            ),
                            c");\n".as_ptr(),
                        )
                    };
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(Self::csa_ccfile(this), c"  USE(".as_ptr()),
                            &raw const var,
                        ),
                        c");\n".as_ptr(),
                    );
                }
                i = i.wrapping_add(1);
            }
        } else {
            let mut i: usize = 0;
            while i < vector_Identifier_ptr::size(&raw const (*signature).parameter_names) {
                {
                    let parameter_name: *const string = &raw const (**vector_Identifier_ptr::op_index_const(
                        &raw const (*signature).parameter_names,
                        i,
                    ))
                    .value;
                    let type_ = *vector_const_Type_ptr::op_index_const(Signature::types(signature), i);
                    let mark_as_used: bool = (*signature).implicit_count > i;
                    let mut var = rt::room!(string);
                    rt::ok!(AddParameter(
                        &raw mut var,
                        i,
                        builtin,
                        &raw mut parameters,
                        &raw mut parameter_types,
                        &raw mut parameter_bindings,
                        mark_as_used
                    ));
                    let _var_2 = rt::guard(&raw mut var);
                    {
                        rt::temp!(t_21, string);
                        rt::temp!(t_22, string);
                        rt::temp!(t_23, string);
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_i8_char_traits_i8_allocator_i8(
                                                    op_shl_char_traits_i8_i8_ptr(
                                                        op_shl_i8_char_traits_i8_allocator_i8(
                                                            op_shl_char_traits_i8_i8_ptr(
                                                                Self::csa_ccfile(this),
                                                                c"  ".as_ptr(),
                                                            ),
                                                            {
                                                                rt::ok!(Type::GetGeneratedTypeName(t_21.p(), type_));
                                                                t_21.live()
                                                            },
                                                        ),
                                                        c" ".as_ptr(),
                                                    ),
                                                    &raw const var,
                                                ),
                                                c" = ".as_ptr(),
                                            ),
                                            c"UncheckedParameter<".as_ptr(),
                                        ),
                                        {
                                            rt::ok!(Type::GetGeneratedTNodeTypeName(t_22.p(), type_));
                                            t_22.live()
                                        },
                                    ),
                                    c">(Descriptor::k".as_ptr(),
                                ),
                                {
                                    CamelifyString(t_23.p(), parameter_name);
                                    t_23.live()
                                },
                            ),
                            c");\n".as_ptr(),
                        )
                    };
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(Self::csa_ccfile(this), c"  USE(".as_ptr()),
                            &raw const var,
                        ),
                        c");\n".as_ptr(),
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        if {
            rt::temp!(t_24, optional_string);
            optional_string::__Cr_to_bool_const_cd2ea({
                Builtin::use_counter_name(t_24.p(), builtin);
                t_24.live()
            })
        } {
            {
                rt::temp!(t_25, optional_string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    Self::csa_ccfile(this),
                                    c"  CodeStubAssembler(state_).CallRuntime(".as_ptr(),
                                ),
                                c"Runtime::kIncrementUseCounter, parameter0, ".as_ptr(),
                            ),
                            c"CodeStubAssembler(state_).SmiConstant(".as_ptr(),
                        ),
                        optional_string::__Cr_op_deref_320d1({
                            Builtin::use_counter_name(t_25.p(), builtin);
                            t_25.live()
                        }),
                    ),
                    c"));\n".as_ptr(),
                )
            };
        }
        {
            rt::temp!(t_27, Stack_const_Type_ptr);
            rt::large_temp!(t_26, CfgAssembler);
            optional_CfgAssembler::op_assign_CfgAssembler_0(&raw mut (*this).assembler_, {
                CfgAssembler::ctor_Stack_const_Type_ptr(t_26.p(), {
                    Stack_const_Type_ptr::ctor(t_27.p(), &raw const parameter_types);
                    t_27.live()
                });
                t_26.live()
            })
        };
        let body_result = rt::ok!(Self::Visit_Statement_ptr(
            this,
            *optional_Statement_ptr::__Cr_op_deref_4471d(&mut Callable::body(builtin as *const Callable))
        ));
        if body_result != rt::ok!(TypeOracle::GetNeverType()) {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_de191(
                    c"control reaches end of builtin, expected return of a value".as_ptr() as *const [i8; 59],
                );
                return rt::nothing();
            };
        }
        if GlobalContext::output_rust() {
            rt::ok!(RustGenerator::EmitBuiltin(
                Self::rust_file(this),
                builtin,
                rt::ok!(CfgAssembler::Result_(Self::assembler(this)))
            ));
            optional_CfgAssembler::op_assign(&raw mut (*this).assembler_, nullopt);
            return;
        }
        let mut csa_generator = rt::room!(CSAGenerator);
        CSAGenerator::ctor(
            &raw mut csa_generator,
            rt::ok!(CfgAssembler::Result_(Self::assembler(this))),
            Self::csa_ccfile(this),
            optional_Kind::new_Kind_0(Builtin::kind(builtin)),
        );
        let _csa_generator = rt::guard(&raw mut csa_generator);
        {
            rt::temp!(t_29, Stack_string);
            rt::temp!(t_28, optional_Stack_string);
            rt::ok!(CSAGenerator::EmitGraph(t_28.p(), &raw mut csa_generator, {
                Stack_string::ctor(t_29.p(), &raw const parameters);
                t_29.live()
            }));
            t_28.live()
        };
        optional_CfgAssembler::op_assign(&raw mut (*this).assembler_, nullopt);
        op_shl_char_traits_i8_i8_ptr(Self::csa_ccfile(this), c"}\n\n".as_ptr());
    }

    pub unsafe fn Visit_VarDeclarationStatement_ptr(
        this: *mut Self,
        stmt: *mut VarDeclarationStatement,
    ) -> *const Type {
        let mut block_bindings = BlockBindings_LocalValue::new(ContextualVariable_6d75::Get());
        let _block_bindings = rt::guard(&raw mut block_bindings);
        rt::ok!(Self::Visit_VarDeclarationStatement_ptr_BlockBindings_Local(this, stmt, &raw mut block_bindings))
    }

    pub unsafe fn Visit_VarDeclarationStatement_ptr_BlockBindings_Local(
        this: *mut Self,
        stmt: *mut VarDeclarationStatement,
        block_bindings: *mut BlockBindings_LocalValue,
    ) -> *const Type {
        // const qualified variables are required to be initialized properly.
        if (*stmt).const_qualified && !(*stmt).initializer.to_bool() {
            {
                ReportError_i8_array_ref_f9f8(
                    c"local constant \"".as_ptr() as *const [i8; 17],
                    &raw mut (*stmt).name,
                    c"\" is not initialized.".as_ptr() as *const [i8; 22],
                );
                return rt::nothing();
            };
        }
        let mut type_ = optional_const_Type_ptr::new();
        if (*stmt).type_.to_bool() {
            type_ = optional_const_Type_ptr::new_const_Type_ptr_0(rt::ok!(TypeVisitor::ComputeType(
                *optional_TypeExpression_ptr::op_deref(&raw mut (*stmt).type_)
            )));
        }
        let mut init_result = optional_VisitResult::new();
        let _init_result = rt::guard(&raw mut init_result);
        if (*stmt).initializer.to_bool() {
            let mut scope = ImplementationVisitor_StackScope::new(this);
            let _scope = rt::guard(&raw mut scope);
            {
                rt::temp!(t_1, VisitResult);
                optional_VisitResult::op_assign_VisitResult_0(&raw mut init_result, {
                    rt::ok!(Self::Visit_Expression_ptr(
                        t_1.p(),
                        this,
                        *optional_Expression_ptr::op_deref(&raw mut (*stmt).initializer)
                    ));
                    t_1.live()
                })
            };
            if type_.to_bool() {
                {
                    rt::temp!(t_3, VisitResult);
                    rt::temp!(t_2, VisitResult);
                    optional_VisitResult::op_assign_VisitResult_0(&raw mut init_result, {
                        rt::ok!(Self::GenerateImplicitConvert(
                            t_2.p(),
                            this,
                            *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut type_),
                            {
                                VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                    t_3.p(),
                                    optional_VisitResult::op_deref(&raw mut init_result),
                                );
                                t_3.live()
                            }
                        ));
                        t_2.live()
                    })
                };
            }
            type_ = optional_const_Type_ptr::new_const_Type_ptr_0(VisitResult::type_(optional_VisitResult::op_arrow(
                &raw mut init_result,
            )));
            let this_4 = *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut type_);
            if ((**(this_4 as *const *const Type_vtable)).IsConstexpr)(this_4) && !(*stmt).const_qualified {
                {
                    rt::temp!(t_6, string);
                    rt::temp!(t_5, MessageBuilder);
                    {
                        MessageBuilder::Throw(MessageBuilder::Position(
                            {
                                Error_i8_array_ref_fa46(
                                    t_5.p(),
                                    c"Use 'const' instead of 'let' for variable '".as_ptr() as *const [i8; 44],
                                    &raw mut (*(*stmt).name).value,
                                    c"' of constexpr type '".as_ptr() as *const [i8; 22],
                                    {
                                        rt::ok!(Type::ToString(
                                            t_6.p(),
                                            *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut type_)
                                        ));
                                        t_6.live()
                                    },
                                    c"'.".as_ptr() as *const [i8; 3],
                                );
                                t_5.live()
                            },
                            (*(*stmt).name).base.pos,
                        ));
                        return rt::nothing();
                    }
                }
            }
            {
                rt::temp!(t_8, VisitResult);
                rt::temp!(t_7, VisitResult);
                optional_VisitResult::op_assign_VisitResult_0(&raw mut init_result, {
                    rt::ok!(ImplementationVisitor_StackScope::Yield(t_7.p(), &raw mut scope, {
                        VisitResult::torque_ctor_VisitResult_ref_dcf38(
                            t_8.p(),
                            optional_VisitResult::op_deref(&raw mut init_result),
                        );
                        t_8.live()
                    }));
                    t_7.live()
                })
            };
        } else {
            let this_9 = *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut type_);
            if ((**(this_9 as *const *const Type_vtable)).IsConstexpr)(this_9) {
                {
                    torque_ReportError_i8_array_ref_i8_array_ref_95_ad178(
                        c"constexpr variables need an initializer".as_ptr() as *const [i8; 40],
                    );
                    return rt::nothing();
                };
            }
            let mut lowered_types = rt::room!(vector_const_Type_ptr);
            rt::ok!(LowerType(&raw mut lowered_types, *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut type_)));
            let _lowered_types = rt::guard(&raw mut lowered_types);
            for t in rt::values(
                vector_const_Type_ptr::begin(&raw mut lowered_types).__i_,
                vector_const_Type_ptr::end(&raw mut lowered_types).__i_,
            ) {
                {
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, string);
                    rt::temp!(t_15, string);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, string);
                    rt::temp!(t_16, string);
                    rt::temp!(t_10, string);
                    rt::temp!(t_17, PushUninitializedInstruction);
                    rt::temp!(t_18, Instruction);
                    rt::ok!(CfgAssembler::Emit(Self::assembler(this), {
                        *t_18.p() = Instruction::new_PushUninitializedInstruction({
                            *t_17.p() = PushUninitializedInstruction::new(TypeOracle::GetTopType(
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                        t_10.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_11.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                                        t_12.p(),
                                                        {
                                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_13.p(), {
                                                op_add_i8_char_traits_i8_allocator_i8(t_14.p(), c"uninitialized variable '".as_ptr(), &raw const (*(*stmt).name).value);
                                                t_14.live()
                                            }, c"' of type ".as_ptr());
                                                            t_13.live()
                                                        },
                                                        {
                                                            rt::ok!(Type::ToString(t_15.p(), t));
                                                            t_15.live()
                                                        },
                                                    );
                                                    t_12.live()
                                                },
                                                c" originally defined at ".as_ptr(),
                                            );
                                            t_11.live()
                                        },
                                        {
                                            PositionAsString(t_16.p(), (*stmt).base.base.pos);
                                            t_16.live()
                                        },
                                    );
                                    t_10.live()
                                },
                                t,
                            ) as *const Type);
                            t_17.live()
                        });
                        t_18.live()
                    }));
                }
            }
            {
                rt::temp!(t_19, VisitResult);
                optional_VisitResult::op_assign_VisitResult_0(&raw mut init_result, {
                    VisitResult::ctor_Type_ptr_StackRange(
                        t_19.p(),
                        *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut type_),
                        CfgAssembler::TopRange(
                            Self::assembler(this),
                            vector_const_Type_ptr::size(&raw const lowered_types),
                        ),
                    );
                    t_19.live()
                })
            };
        }
        rt::large!(ref_, LocationReference);
        {
            rt::temp!(t_20, VisitResult);
            rt::temp!(t_21, string);
            rt::temp!(t_22, VisitResult);
            if (*stmt).const_qualified {
                LocationReference::Temporary(
                    ref_,
                    {
                        VisitResult::torque_ctor_VisitResult_ref_dcf38(
                            t_20.p(),
                            optional_VisitResult::op_deref(&raw mut init_result),
                        );
                        t_20.live()
                    },
                    {
                        op_add_i8_char_traits_i8_allocator_i8(
                            t_21.p(),
                            c"const ".as_ptr(),
                            &raw const (*(*stmt).name).value,
                        );
                        t_21.live()
                    },
                );
            } else {
                LocationReference::VariableAccess(
                    ref_,
                    {
                        VisitResult::torque_ctor_VisitResult_ref_dcf38(
                            t_22.p(),
                            optional_VisitResult::op_deref(&raw mut init_result),
                        );
                        t_22.live()
                    },
                    optional_Binding_LocalValue_ptr::new_nullopt_t(nullopt),
                );
            }
        }
        let _ref = rt::guard(ref_);
        {
            rt::large_temp!(t_24, LocationReference);
            rt::large_temp!(t_23, LocalValue);
            rt::ok!(BlockBindings_LocalValue::Add_Identifier_ptr(
                block_bindings,
                (*stmt).name,
                {
                    LocalValue::ctor_LocationReference(t_23.p(), {
                        LocationReference::torque_ctor_LocationReference_ref_5a2c3(t_24.p(), ref_);
                        t_24.live()
                    });
                    t_23.live()
                },
                false
            ))
        };
        rt::ok!(TypeOracle::GetVoidType())
    }

    pub unsafe fn Visit_TailCallStatement_ptr(this: *mut Self, stmt: *mut TailCallStatement) -> *const Type {
        rt::temp!(t_1, VisitResult);
        VisitResult::type_({
            rt::ok!(Self::Visit_CallExpression_ptr(t_1.p(), this, (*stmt).call, true));
            t_1.live()
        })
    }

    pub unsafe fn Visit_ConditionalExpression_ptr(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut ConditionalExpression,
    ) {
        let true_block: *mut Block = {
            rt::temp!(t_1, optional_Stack_const_Type_ptr);
            CfgAssembler::NewBlock(
                Self::assembler(this),
                {
                    optional_Stack_const_Type_ptr::__Cr_ctor_Stack_const_Type_ptr_ref_0_Stack_const_Type_ptr_ref_389_47031(t_1.p(), CfgAssembler::CurrentStack(Self::assembler(this)));
                    t_1.live()
                },
                false,
            )
        };
        let false_block: *mut Block = {
            rt::temp!(t_2, optional_Stack_const_Type_ptr);
            CfgAssembler::NewBlock(
                Self::assembler(this),
                {
                    optional_Stack_const_Type_ptr::__Cr_ctor_Stack_const_Type_ptr_ref_0_Stack_const_Type_ptr_ref_389_47031(t_2.p(), CfgAssembler::CurrentStack(Self::assembler(this)));
                    t_2.live()
                },
                false,
            )
        };
        let done_block = CfgAssembler::NewBlock(
            Self::assembler(this),
            &mut rt::scoped(optional_Stack_const_Type_ptr::new(nullopt)).0,
            false,
        );
        let true_conversion_block = CfgAssembler::NewBlock(
            Self::assembler(this),
            &mut rt::scoped(optional_Stack_const_Type_ptr::new(nullopt)).0,
            false,
        );
        rt::ok!(Self::GenerateExpressionBranch(this, (*expr).condition, true_block, false_block));
        *ret = VisitResult::new();
        let _left = rt::guard(ret);
        let mut right = VisitResult::new();
        let _right = rt::guard(&raw mut right);
        {
            // The code for both paths of the conditional need to be generated first
            // before evaluating the conditional expression because the common type of
            // the result of both the true and false of the condition needs to be known
            // to convert both branches to a common type.
            CfgAssembler::Bind(Self::assembler(this), true_block);
            let mut left_scope = ImplementationVisitor_StackScope::new(this);
            let _left_scope = rt::guard(&raw mut left_scope);
            {
                rt::temp!(t_3, VisitResult);
                VisitResult::torque_op_assign_VisitResult_ref_6850e(ret, {
                    rt::ok!(Self::Visit_Expression_ptr(t_3.p(), this, (*expr).if_true));
                    t_3.live()
                })
            };
            rt::ok!(CfgAssembler::Goto(Self::assembler(this), true_conversion_block));
            let mut common_type = std::ptr::null::<Type>();
            {
                CfgAssembler::Bind(Self::assembler(this), false_block);
                let mut right_scope = ImplementationVisitor_StackScope::new(this);
                let _right_scope = rt::guard(&raw mut right_scope);
                {
                    rt::temp!(t_4, VisitResult);
                    VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut right, {
                        rt::ok!(Self::Visit_Expression_ptr(t_4.p(), this, (*expr).if_false));
                        t_4.live()
                    })
                };
                common_type =
                    rt::ok!(Self::GetCommonType(this, VisitResult::type_(ret), VisitResult::type_(&raw const right)));
                {
                    rt::temp!(t_7, VisitResult);
                    rt::temp!(t_6, VisitResult);
                    rt::temp!(t_5, VisitResult);
                    VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut right, {
                        rt::ok!(ImplementationVisitor_StackScope::Yield(t_5.p(), &raw mut right_scope, {
                            rt::ok!(Self::GenerateImplicitConvert(t_6.p(), this, common_type, {
                                VisitResult::torque_ctor_VisitResult_ref_dcf38(t_7.p(), &raw const right);
                                t_7.live()
                            }));
                            t_6.live()
                        }));
                        t_5.live()
                    })
                };
                rt::ok!(CfgAssembler::Goto(Self::assembler(this), done_block));
            }
            CfgAssembler::Bind(Self::assembler(this), true_conversion_block);
            {
                rt::temp!(t_10, VisitResult);
                rt::temp!(t_9, VisitResult);
                rt::temp!(t_8, VisitResult);
                VisitResult::torque_op_assign_VisitResult_ref_6850e(ret, {
                    rt::ok!(ImplementationVisitor_StackScope::Yield(t_8.p(), &raw mut left_scope, {
                        rt::ok!(Self::GenerateImplicitConvert(t_9.p(), this, common_type, {
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(t_10.p(), ret);
                            t_10.live()
                        }));
                        t_9.live()
                    }));
                    t_8.live()
                })
            };
            rt::ok!(CfgAssembler::Goto(Self::assembler(this), done_block));
        }
        CfgAssembler::Bind(Self::assembler(this), done_block);
        let _cmp = CmpEQImpl_VisitResult_ref_VisitResult_ref(ret, &raw const right);
        rt::check!(_cmp, V8_Fatal, c"left == right");
        _left.forget();
    }

    pub unsafe fn Visit_LogicalOrExpression_ptr(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut LogicalOrExpression,
    ) {
        let mut outer_scope = ImplementationVisitor_StackScope::new(this);
        let _outer_scope = rt::guard(&raw mut outer_scope);
        let mut left_result = rt::room!(VisitResult);
        rt::ok!(Self::Visit_Expression_ptr(&raw mut left_result, this, (*expr).left));
        let _left_result = rt::guard(&raw mut left_result);
        if Type::IsConstexprBool(VisitResult::type_(&raw const left_result)) {
            let mut right_result = rt::room!(VisitResult);
            rt::ok!(Self::Visit_Expression_ptr(&raw mut right_result, this, (*expr).right));
            let _right_result = rt::guard(&raw mut right_result);
            if !Type::IsConstexprBool(VisitResult::type_(&raw const right_result)) {
                {
                    torque_ReportError_i8_array_ref_i8_array_ref_95_984ff(
                        c"expected type constexpr bool on right-hand side of operator ||".as_ptr() as *const [i8; 63],
                    );
                    return rt::nothing();
                };
            }
            {
                rt::temp!(t_5, string);
                rt::temp!(t_4, string);
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                rt::temp!(t_1, string);
                VisitResult::ctor_Type_ptr_string_ref(ret, rt::ok!(TypeOracle::GetConstexprBoolType()), {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_2.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_3.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                                t_4.p(),
                                                {
                                                    string::ctor_0(t_5.p(), c"(".as_ptr(), rt::zeroed!(allocator_i8));
                                                    t_5.live()
                                                },
                                                VisitResult::constexpr_value(&raw const left_result),
                                            );
                                            t_4.live()
                                        },
                                        c" || ".as_ptr(),
                                    );
                                    t_3.live()
                                },
                                VisitResult::constexpr_value(&raw const right_result),
                            );
                            t_2.live()
                        },
                        c")".as_ptr(),
                    );
                    t_1.live()
                });
            }
            return;
        }
        let true_block = CfgAssembler::NewBlock(
            Self::assembler(this),
            &mut rt::scoped(optional_Stack_const_Type_ptr::new(nullopt)).0,
            false,
        );
        let false_block = CfgAssembler::NewBlock(
            Self::assembler(this),
            &mut rt::scoped(optional_Stack_const_Type_ptr::new(nullopt)).0,
            false,
        );
        let done_block = CfgAssembler::NewBlock(
            Self::assembler(this),
            &mut rt::scoped(optional_Stack_const_Type_ptr::new(nullopt)).0,
            false,
        );
        {
            rt::temp!(t_7, VisitResult);
            rt::temp!(t_6, VisitResult);
            VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut left_result, {
                rt::ok!(Self::GenerateImplicitConvert(t_6.p(), this, rt::ok!(TypeOracle::GetBoolType()), {
                    VisitResult::torque_ctor_VisitResult_ref_dcf38(t_7.p(), &raw const left_result);
                    t_7.live()
                }));
                t_6.live()
            })
        };
        rt::ok!(Self::GenerateBranch(this, &raw const left_result, true_block, false_block));
        CfgAssembler::Bind(Self::assembler(this), true_block);
        let mut true_result = rt::room!(VisitResult);
        rt::ok!(Self::GenerateBoolConstant(&raw mut true_result, this, true));
        let _true_result = rt::guard(&raw mut true_result);
        rt::ok!(CfgAssembler::Goto(Self::assembler(this), done_block));
        CfgAssembler::Bind(Self::assembler(this), false_block);
        let mut false_result = VisitResult::new();
        let _false_result = rt::guard(&raw mut false_result);
        {
            let mut false_block_scope = ImplementationVisitor_StackScope::new(this);
            let _false_block_scope = rt::guard(&raw mut false_block_scope);
            {
                rt::temp!(t_10, VisitResult);
                rt::temp!(t_9, VisitResult);
                rt::temp!(t_8, VisitResult);
                VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut false_result, {
                    rt::ok!(ImplementationVisitor_StackScope::Yield(t_8.p(), &raw mut false_block_scope, {
                        rt::ok!(Self::GenerateImplicitConvert(t_9.p(), this, rt::ok!(TypeOracle::GetBoolType()), {
                            rt::ok!(Self::Visit_Expression_ptr(t_10.p(), this, (*expr).right));
                            t_10.live()
                        }));
                        t_9.live()
                    }));
                    t_8.live()
                })
            };
        }
        rt::ok!(CfgAssembler::Goto(Self::assembler(this), done_block));
        CfgAssembler::Bind(Self::assembler(this), done_block);
        {
            rt::temp!(t_11, VisitResult);
            rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut outer_scope, {
                VisitResult::torque_ctor_VisitResult_ref_dcf38(t_11.p(), &raw const true_result);
                t_11.live()
            }));
        }
    }

    pub unsafe fn Visit_LogicalAndExpression_ptr(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut LogicalAndExpression,
    ) {
        let mut outer_scope = ImplementationVisitor_StackScope::new(this);
        let _outer_scope = rt::guard(&raw mut outer_scope);
        let mut left_result = rt::room!(VisitResult);
        rt::ok!(Self::Visit_Expression_ptr(&raw mut left_result, this, (*expr).left));
        let _left_result = rt::guard(&raw mut left_result);
        if Type::IsConstexprBool(VisitResult::type_(&raw const left_result)) {
            let mut right_result = rt::room!(VisitResult);
            rt::ok!(Self::Visit_Expression_ptr(&raw mut right_result, this, (*expr).right));
            let _right_result = rt::guard(&raw mut right_result);
            if !Type::IsConstexprBool(VisitResult::type_(&raw const right_result)) {
                {
                    torque_ReportError_i8_array_ref_i8_array_ref_95_984ff(
                        c"expected type constexpr bool on right-hand side of operator &&".as_ptr() as *const [i8; 63],
                    );
                    return rt::nothing();
                };
            }
            {
                rt::temp!(t_5, string);
                rt::temp!(t_4, string);
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                rt::temp!(t_1, string);
                VisitResult::ctor_Type_ptr_string_ref(ret, rt::ok!(TypeOracle::GetConstexprBoolType()), {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_2.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_3.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                                t_4.p(),
                                                {
                                                    string::ctor_0(t_5.p(), c"(".as_ptr(), rt::zeroed!(allocator_i8));
                                                    t_5.live()
                                                },
                                                VisitResult::constexpr_value(&raw const left_result),
                                            );
                                            t_4.live()
                                        },
                                        c" && ".as_ptr(),
                                    );
                                    t_3.live()
                                },
                                VisitResult::constexpr_value(&raw const right_result),
                            );
                            t_2.live()
                        },
                        c")".as_ptr(),
                    );
                    t_1.live()
                });
            }
            return;
        }
        let true_block = CfgAssembler::NewBlock(
            Self::assembler(this),
            &mut rt::scoped(optional_Stack_const_Type_ptr::new(nullopt)).0,
            false,
        );
        let false_block = CfgAssembler::NewBlock(
            Self::assembler(this),
            &mut rt::scoped(optional_Stack_const_Type_ptr::new(nullopt)).0,
            false,
        );
        let done_block = CfgAssembler::NewBlock(
            Self::assembler(this),
            &mut rt::scoped(optional_Stack_const_Type_ptr::new(nullopt)).0,
            false,
        );
        {
            rt::temp!(t_7, VisitResult);
            rt::temp!(t_6, VisitResult);
            VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut left_result, {
                rt::ok!(Self::GenerateImplicitConvert(t_6.p(), this, rt::ok!(TypeOracle::GetBoolType()), {
                    VisitResult::torque_ctor_VisitResult_ref_dcf38(t_7.p(), &raw const left_result);
                    t_7.live()
                }));
                t_6.live()
            })
        };
        rt::ok!(Self::GenerateBranch(this, &raw const left_result, true_block, false_block));
        CfgAssembler::Bind(Self::assembler(this), true_block);
        let mut true_result = VisitResult::new();
        let _true_result = rt::guard(&raw mut true_result);
        {
            let mut true_block_scope = ImplementationVisitor_StackScope::new(this);
            let _true_block_scope = rt::guard(&raw mut true_block_scope);
            let mut right_result = rt::room!(VisitResult);
            rt::ok!(Self::Visit_Expression_ptr(&raw mut right_result, this, (*expr).right));
            let _right_result_2 = rt::guard(&raw mut right_result);
            if !Self::TryGetSourceForBitfieldExpression(this, (*expr).left).is_null()
                && !Self::TryGetSourceForBitfieldExpression(this, (*expr).right).is_null()
                && op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                    &raw const (*Self::TryGetSourceForBitfieldExpression(this, (*expr).left)).value,
                    &raw const (*Self::TryGetSourceForBitfieldExpression(this, (*expr).right)).value,
                )
            {
                {
                    rt::temp!(t_8, MessageBuilder);
                    torque_Lint_i8_array_ref_i8_array_ref_84_2b12d(t_8.p(), c"Please use & rather than && when checking multiple bitfield values, to avoid complexity in generated code.".as_ptr() as *const [i8; 107]);
                    t_8.live()
                };
            }
            {
                rt::temp!(t_11, VisitResult);
                rt::temp!(t_10, VisitResult);
                rt::temp!(t_9, VisitResult);
                VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut true_result, {
                    rt::ok!(ImplementationVisitor_StackScope::Yield(t_9.p(), &raw mut true_block_scope, {
                        rt::ok!(Self::GenerateImplicitConvert(t_10.p(), this, rt::ok!(TypeOracle::GetBoolType()), {
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(t_11.p(), &raw const right_result);
                            t_11.live()
                        }));
                        t_10.live()
                    }));
                    t_9.live()
                })
            };
        }
        rt::ok!(CfgAssembler::Goto(Self::assembler(this), done_block));
        CfgAssembler::Bind(Self::assembler(this), false_block);
        let mut false_result = rt::room!(VisitResult);
        rt::ok!(Self::GenerateBoolConstant(&raw mut false_result, this, false));
        let _false_result = rt::guard(&raw mut false_result);
        rt::ok!(CfgAssembler::Goto(Self::assembler(this), done_block));
        CfgAssembler::Bind(Self::assembler(this), done_block);
        {
            rt::temp!(t_12, VisitResult);
            rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut outer_scope, {
                VisitResult::torque_ctor_VisitResult_ref_dcf38(t_12.p(), &raw const true_result);
                t_12.live()
            }));
        }
    }

    pub unsafe fn Visit_IncrementDecrementExpression_ptr(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut IncrementDecrementExpression,
    ) {
        let mut scope = ImplementationVisitor_StackScope::new(this);
        let _scope = rt::guard(&raw mut scope);
        rt::large!(location_ref, LocationReference);
        rt::ok!(Self::GetLocationReference(location_ref, this, (*expr).location));
        let _location_ref = rt::guard(location_ref);
        let mut current_value = rt::room!(VisitResult);
        rt::ok!(Self::GenerateFetchFromLocation(&raw mut current_value, this, location_ref));
        let _current_value = rt::guard(&raw mut current_value);
        let mut one = rt::room!(VisitResult);
        {
            rt::temp!(t_1, string);
            VisitResult::ctor_Type_ptr_string_ref(&raw mut one, rt::ok!(TypeOracle::GetConstInt31Type()), {
                string::ctor_0(t_1.p(), c"1".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        let _one = rt::guard(&raw mut one);
        let mut args = Arguments::new();
        let _args = rt::guard(&raw mut args);
        {
            rt::temp!(t_3, [VisitResult; 2]);
            rt::temp!(t_2, VisitResultVector);
            VisitResultVector::op_assign(&raw mut args.parameters, {
                VisitResultVector::ctor_initializer_list_VisitResult(
                    t_2.p(),
                    initializer_list_VisitResult {
                        __begin_: {
                            {
                                let a_4 = t_3.p() as *mut VisitResult;
                                VisitResult::torque_ctor_VisitResult_ref_dcf38(a_4, &raw const current_value);
                                VisitResult::torque_ctor_VisitResult_ref_dcf38(a_4.add(1), &raw const one);
                            }
                            t_3.live()
                        } as *const VisitResult,
                        __size_: 2,
                    },
                );
                t_2.live()
            })
        };
        let mut assignment_value = rt::room!(VisitResult);
        {
            rt::temp!(t_5, string);
            rt::temp!(t_6, Arguments);
            rt::temp!(t_7, vector_const_Type_ptr);
            rt::ok!(Self::GenerateCall(
                &raw mut assignment_value,
                this,
                {
                    string::ctor_0(
                        t_5.p(),
                        if (*expr).op == increment_decrement_operator::kIncrement {
                            c"+".as_ptr() as *const [i8; 2]
                        } else {
                            c"-".as_ptr() as *const [i8; 2]
                        } as *const i8,
                        rt::zeroed!(allocator_i8),
                    );
                    t_5.live()
                },
                {
                    Arguments::ctor(t_6.p(), &raw const args);
                    t_6.live()
                },
                {
                    *t_7.p() = vector_const_Type_ptr::new();
                    t_7.live()
                },
                false
            ));
        }
        let _assignment_value = rt::guard(&raw mut assignment_value);
        rt::ok!(Self::GenerateAssignToLocation(this, location_ref, &raw const assignment_value));
        {
            rt::temp!(t_8, VisitResult);
            rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut scope, {
                VisitResult::torque_ctor_VisitResult_ref_dcf38(
                    t_8.p(),
                    if (*expr).postfix { &raw mut current_value } else { &raw mut assignment_value },
                );
                t_8.live()
            }));
        }
    }

    pub unsafe fn Visit_AssignmentExpression_ptr(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut AssignmentExpression,
    ) {
        let mut scope = ImplementationVisitor_StackScope::new(this);
        let _scope = rt::guard(&raw mut scope);
        rt::large!(location_ref, LocationReference);
        rt::ok!(Self::GetLocationReference(location_ref, this, (*expr).location));
        let _location_ref = rt::guard(location_ref);
        let mut assignment_value = VisitResult::new();
        let _assignment_value = rt::guard(&raw mut assignment_value);
        if optional_string::__Cr_to_bool_const_cd2ea(&raw const (*expr).op) {
            let mut location_value = rt::room!(VisitResult);
            rt::ok!(Self::GenerateFetchFromLocation(&raw mut location_value, this, location_ref));
            let _location_value = rt::guard(&raw mut location_value);
            {
                rt::temp!(t_1, VisitResult);
                VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut assignment_value, {
                    rt::ok!(Self::Visit_Expression_ptr(t_1.p(), this, (*expr).value));
                    t_1.live()
                })
            };
            let mut args = Arguments::new();
            let _args = rt::guard(&raw mut args);
            {
                rt::temp!(t_3, [VisitResult; 2]);
                rt::temp!(t_2, VisitResultVector);
                VisitResultVector::op_assign(&raw mut args.parameters, {
                    VisitResultVector::ctor_initializer_list_VisitResult(
                        t_2.p(),
                        initializer_list_VisitResult {
                            __begin_: {
                                {
                                    let a_4 = t_3.p() as *mut VisitResult;
                                    VisitResult::torque_ctor_VisitResult_ref_dcf38(a_4, &raw const location_value);
                                    VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                        a_4.add(1),
                                        &raw const assignment_value,
                                    );
                                }
                                t_3.live()
                            } as *const VisitResult,
                            __size_: 2,
                        },
                    );
                    t_2.live()
                })
            };
            {
                rt::temp!(t_6, string);
                rt::temp!(t_7, Arguments);
                rt::temp!(t_8, vector_const_Type_ptr);
                rt::temp!(t_5, VisitResult);
                VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut assignment_value, {
                    rt::ok!(Self::GenerateCall(
                        t_5.p(),
                        this,
                        {
                            string::__Cr_ctor_string_ref_366d5(
                                t_6.p(),
                                optional_string::__Cr_op_deref_83742(&raw mut (*expr).op),
                            );
                            t_6.live()
                        },
                        {
                            Arguments::ctor(t_7.p(), &raw const args);
                            t_7.live()
                        },
                        {
                            *t_8.p() = vector_const_Type_ptr::new();
                            t_8.live()
                        },
                        false
                    ));
                    t_5.live()
                })
            };
            rt::ok!(Self::GenerateAssignToLocation(this, location_ref, &raw const assignment_value));
        } else {
            {
                rt::temp!(t_9, VisitResult);
                VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut assignment_value, {
                    rt::ok!(Self::Visit_Expression_ptr(t_9.p(), this, (*expr).value));
                    t_9.live()
                })
            };
            rt::ok!(Self::GenerateAssignToLocation(this, location_ref, &raw const assignment_value));
        }
        {
            rt::temp!(t_10, VisitResult);
            rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut scope, {
                VisitResult::torque_ctor_VisitResult_ref_dcf38(t_10.p(), &raw const assignment_value);
                t_10.live()
            }));
        }
    }

    pub unsafe fn Visit_FloatingPointLiteralExpression_ptr(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut FloatingPointLiteralExpression,
    ) {
        let result_type = rt::ok!(TypeOracle::GetConstFloat64Type());
        if GlobalContext::output_rust() {
            {
                rt::temp!(t_1, string);
                VisitResult::ctor_Type_ptr_string_ref(ret, result_type, {
                    RustBorder::Literal(t_1.p(), (*expr).value);
                    t_1.live()
                });
            }
            return;
        }
        rt::large!(str_, stringstream);
        stringstream::ctor(str_);
        let _str = rt::guard(str_);
        ostream::op_shl_f64(
            op_shl_i8_char_traits_i8((str_ as *mut u8).add(16) as *mut ostream, __Cr_setprecision_i32_5d1db(15 + 1)),
            (*expr).value,
        );
        {
            rt::temp!(t_2, string);
            VisitResult::ctor_Type_ptr_string_ref(ret, result_type, {
                stringstream::str__const(t_2.p(), str_);
                t_2.live()
            });
        }
    }

    pub unsafe fn Visit_IntegerLiteralExpression_ptr(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut IntegerLiteralExpression,
    ) {
        let result_type = rt::ok!(TypeOracle::GetIntegerLiteralType());
        if GlobalContext::output_rust() {
            {
                rt::temp!(t_1, string);
                VisitResult::ctor_Type_ptr_string_ref(ret, result_type, {
                    RustBorder::Literal_IntegerLiteral_ref(t_1.p(), &raw const (*expr).value);
                    t_1.live()
                });
            }
            return;
        }
        rt::large!(str_, stringstream);
        stringstream::ctor(str_);
        let _str = rt::guard(str_);
        op_shl_char_traits_i8_i8_ptr(
            ostream::__Cr_op_shl_fn_912af(
                ostream::op_shl_usize(
                    ostream::__Cr_op_shl_fn_912af(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                (str_ as *mut u8).add(16) as *mut ostream,
                                c"IntegerLiteral(".as_ptr(),
                            ),
                            if (*expr).value.is_negative() { c"true, 0x".as_ptr() } else { c"false, 0x".as_ptr() },
                        ),
                        Some(hex),
                    ),
                    (*expr).value.absolute_value(),
                ),
                Some(dec),
            ),
            c"ull)".as_ptr(),
        );
        {
            rt::temp!(t_2, string);
            VisitResult::ctor_Type_ptr_string_ref(ret, result_type, {
                stringstream::str__const(t_2.p(), str_);
                t_2.live()
            });
        }
    }

    pub unsafe fn Visit_AssumeTypeImpossibleExpression_ptr(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut AssumeTypeImpossibleExpression,
    ) {
        rt::ok!(Self::Visit_Expression_ptr(ret, this, (*expr).expression));
        let _result = rt::guard(ret);
        let result_type =
            rt::ok!(SubtractType(VisitResult::type_(ret), rt::ok!(TypeVisitor::ComputeType((*expr).excluded_type))));
        if Type::IsNever(result_type) {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_3c1d7(c"unreachable code".as_ptr() as *const [i8; 17]);
                return rt::nothing();
            };
        }
        let _cmp: bool = {
            rt::temp!(t_1, vector_const_Type_ptr);
            let mut t_3 = rt::room!([*const Type; 1]);
            rt::temp!(t_2, vector_const_Type_ptr);
            CmpEQImpl_35ac(
                {
                    rt::ok!(LowerType(t_1.p(), result_type));
                    t_1.live()
                },
                {
                    vector_const_Type_ptr::ctor_initializer_list_const_Type_ptr(
                        t_2.p(),
                        initializer_list_const_Type_ptr {
                            __begin_: {
                                t_3 = [result_type];
                                &raw const t_3
                            } as *const *const Type,
                            __size_: 1,
                        },
                    );
                    t_2.live()
                },
            )
        };
        rt::check!(_cmp, V8_Fatal, c"LowerType(result_type) == TypeVector{result_type}");
        rt::ok!(CfgAssembler::Emit(
            Self::assembler(this),
            &mut rt::scoped(Instruction::new_UnsafeCastInstruction(
                &mut rt::scoped(UnsafeCastInstruction::new(result_type)).0
            ))
            .0
        ));
        VisitResult::SetType(ret, result_type);
        _result.forget();
    }

    pub unsafe fn Visit_StringLiteralExpression_ptr(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut StringLiteralExpression,
    ) {
        {
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            VisitResult::ctor_Type_ptr_string_ref(ret, rt::ok!(TypeOracle::GetConstStringType()), {
                ConstexprString(t_1.p(), {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_3740(t_3.p(), c"\"".as_ptr(), {
                                string::substr(
                                    t_4.p(),
                                    &raw const (*expr).literal,
                                    1,
                                    string::size(&raw const (*expr).literal).wrapping_sub(2),
                                );
                                t_4.live()
                            });
                            t_3.live()
                        },
                        c"\"".as_ptr(),
                    );
                    t_2.live()
                });
                t_1.live()
            });
        }
    }

    pub unsafe fn GetBuiltinCode(ret: *mut VisitResult, this: *mut Self, builtin: *mut Builtin) {
        if Callable::IsExternal(builtin as *const Callable) || Builtin::kind(builtin) as i32 != Builtin::kStub as i32 {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_eef64(
                    c"creating function pointers is only allowed for internal builtins with stub linkage".as_ptr()
                        as *const [i8; 83],
                );
                return rt::nothing();
            };
        }
        let type_: *const Type = {
            rt::temp!(t_1, vector_const_Type_ptr);
            rt::ok!(TypeOracle::GetBuiltinPointerType(
                {
                    vector_const_Type_ptr::ctor_vector_const_Type_ptr_ref(
                        t_1.p(),
                        &raw const (*Callable::signature(builtin as *const Callable)).parameter_types.types,
                    );
                    t_1.live()
                },
                (*Callable::signature(builtin as *const Callable)).return_type
            )) as *const Type
        };
        {
            rt::temp!(t_3, string);
            rt::temp!(t_2, PushBuiltinPointerInstruction);
            rt::temp!(t_4, Instruction);
            rt::ok!(CfgAssembler::Emit(Self::assembler(this), {
                *t_4.p() = Instruction::new_PushBuiltinPointerInstruction({
                    PushBuiltinPointerInstruction::ctor_string(
                        t_2.p(),
                        {
                            string::__Cr_ctor_string_ref_366d5(
                                t_3.p(),
                                Callable::ExternalName(builtin as *const Callable),
                            );
                            t_3.live()
                        },
                        type_,
                    );
                    t_2.live()
                });
                t_4.live()
            }));
        }
        VisitResult::ctor_Type_ptr_StackRange(ret, type_, CfgAssembler::TopRange(Self::assembler(this), 1));
    }

    pub unsafe fn Visit_LocationExpression_ptr(ret: *mut VisitResult, this: *mut Self, expr: *mut LocationExpression) {
        let mut scope = ImplementationVisitor_StackScope::new(this);
        let _scope = rt::guard(&raw mut scope);
        {
            rt::large_temp!(t_2, LocationReference);
            rt::temp!(t_1, VisitResult);
            rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut scope, {
                rt::ok!(Self::GenerateFetchFromLocation(t_1.p(), this, {
                    rt::ok!(Self::GetLocationReference(t_2.p(), this, expr as *mut Expression));
                    t_2.live()
                }));
                t_1.live()
            }));
        }
    }

    pub unsafe fn Visit_FieldAccessExpression_ptr(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut FieldAccessExpression,
    ) {
        let mut scope = ImplementationVisitor_StackScope::new(this);
        let _scope = rt::guard(&raw mut scope);
        rt::large!(location, LocationReference);
        rt::ok!(Self::GetLocationReference_FieldAccessExpression_ptr(location, this, expr));
        let _location = rt::guard(location);
        if LocationReference::IsBitFieldAccess(location) {
            let identifier = IdentifierExpression::DynamicCast((*expr).object as *mut AstNode);
            if !identifier.is_null() {
                *unordered_map_9a6c::__Cr_op_index_Expression_ptr_ref_e19a7(
                    &raw mut (*this).bitfield_expressions_,
                    &mut &raw const (*expr).base.base,
                ) = (*identifier).name;
            }
        }
        {
            rt::temp!(t_1, VisitResult);
            rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut scope, {
                rt::ok!(Self::GenerateFetchFromLocation(t_1.p(), this, location));
                t_1.live()
            }));
        }
    }

    pub unsafe fn Visit_GotoStatement_ptr(this: *mut Self, stmt: *mut GotoStatement) -> *const Type {
        let label = rt::ok!(Self::LookupLabel(this, &raw const (*(*stmt).label).value));
        let mut parameter_count = vector_const_Type_ptr::size(&raw const (*label).base.parameter_types);
        if vector_Expression_ptr::size(&raw const (*stmt).arguments) != parameter_count {
            {
                ReportError_i8_array_ref_540f(
                    c"goto to label has incorrect number of parameters (expected ".as_ptr() as *const [i8; 60],
                    &raw mut parameter_count,
                    c" found ".as_ptr() as *const [i8; 8],
                    &mut vector_Expression_ptr::size(&raw const (*stmt).arguments),
                    c")".as_ptr() as *const [i8; 2],
                );
                return rt::nothing();
            };
        }
        if GlobalContext::collect_language_server_data() {
            LanguageServerData::AddDefinition(
                (*(*stmt).label).base.pos,
                Binding_LocalLabel::declaration_position(label),
            );
        }
        if GlobalContext::collect_kythe_data() {
            KytheData::AddBindingUse((*(*stmt).label).base.pos, label);
        }
        let mut i: usize = 0;
        let mut arguments = CfgAssembler::TopRange(Self::assembler(this), 0);
        let range_1: *mut vector_Expression_ptr = &raw mut (*stmt).arguments;
        for e in rt::values(vector_Expression_ptr::begin(range_1).__i_, vector_Expression_ptr::end(range_1).__i_) {
            let mut scope = ImplementationVisitor_StackScope::new(this);
            let _scope = rt::guard(&raw mut scope);
            let mut result = rt::room!(VisitResult);
            rt::ok!(Self::Visit_Expression_ptr(&raw mut result, this, e));
            let _result = rt::guard(&raw mut result);
            let parameter_type = *vector_const_Type_ptr::op_index(&raw mut (*label).base.parameter_types, i);
            i = i.wrapping_add(1);
            {
                rt::temp!(t_2, VisitResult);
                rt::temp!(t_1, VisitResult);
                VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut result, {
                    rt::ok!(Self::GenerateImplicitConvert(t_1.p(), this, parameter_type, {
                        VisitResult::torque_ctor_VisitResult_ref_dcf38(t_2.p(), &raw const result);
                        t_2.live()
                    }));
                    t_1.live()
                })
            };
            {
                rt::temp!(t_4, VisitResult);
                rt::temp!(t_3, VisitResult);
                StackRange::Extend(
                    &raw mut arguments,
                    *VisitResult::stack_range({
                        rt::ok!(ImplementationVisitor_StackScope::Yield(t_3.p(), &raw mut scope, {
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(t_4.p(), &raw const result);
                            t_4.live()
                        }));
                        t_3.live()
                    }),
                );
            }
        }
        rt::ok!(CfgAssembler::Goto_usize(Self::assembler(this), (*label).base.block, arguments.Size()));
        rt::ok!(TypeOracle::GetNeverType())
    }

    pub unsafe fn Visit_IfStatement_ptr(this: *mut Self, stmt: *mut IfStatement) -> *const Type {
        let has_else: bool = (*stmt).if_false.base.base.base.base.base.has_value();
        if (*stmt).is_constexpr {
            let mut expression_result = rt::room!(VisitResult);
            rt::ok!(Self::Visit_Expression_ptr(&raw mut expression_result, this, (*stmt).condition));
            let _expression_result = rt::guard(&raw mut expression_result);
            if VisitResult::type_(&raw const expression_result) != rt::ok!(TypeOracle::GetConstexprBoolType()) {
                rt::large!(stream, stringstream);
                stringstream::ctor(stream);
                let _stream = rt::guard(stream);
                rt::ok!(op_shl(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (stream as *mut u8).add(16) as *mut ostream,
                            c"expression should return type constexpr bool ".as_ptr()
                        ),
                        c"but returns type ".as_ptr()
                    ),
                    VisitResult::type_(&raw const expression_result)
                ));
                {
                    rt::temp!(t_1, string);
                    {
                        ReportError_string({
                            stringstream::str__const(t_1.p(), stream);
                            t_1.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            let true_block = CfgAssembler::NewBlock(
                Self::assembler(this),
                &mut rt::scoped(optional_Stack_const_Type_ptr::new(nullopt)).0,
                false,
            );
            let false_block = CfgAssembler::NewBlock(
                Self::assembler(this),
                &mut rt::scoped(optional_Stack_const_Type_ptr::new(nullopt)).0,
                false,
            );
            let mut done_block = CfgAssembler::NewBlock(
                Self::assembler(this),
                &mut rt::scoped(optional_Stack_const_Type_ptr::new(nullopt)).0,
                false,
            );
            {
                rt::temp!(t_3, string);
                rt::temp!(t_2, ConstexprBranchInstruction);
                rt::temp!(t_4, Instruction);
                rt::ok!(CfgAssembler::Emit(Self::assembler(this), {
                    *t_4.p() = Instruction::new_ConstexprBranchInstruction({
                        ConstexprBranchInstruction::ctor_string(
                            t_2.p(),
                            {
                                string::__Cr_ctor_string_ref_366d5(
                                    t_3.p(),
                                    VisitResult::constexpr_value(&raw const expression_result),
                                );
                                t_3.live()
                            },
                            true_block,
                            false_block,
                        );
                        t_2.live()
                    });
                    t_4.live()
                }));
            }
            CfgAssembler::Bind(Self::assembler(this), true_block);
            let left_result = rt::ok!(Self::Visit_Statement_ptr(this, (*stmt).if_true));
            if left_result == rt::ok!(TypeOracle::GetVoidType()) {
                rt::ok!(CfgAssembler::Goto(Self::assembler(this), done_block));
            }
            CfgAssembler::Bind(Self::assembler(this), false_block);
            let mut right_result = rt::ok!(TypeOracle::GetVoidType());
            if has_else {
                right_result = rt::ok!(Self::Visit_Statement_ptr(
                    this,
                    *optional_Statement_ptr::__Cr_op_deref_e0d32(&raw mut (*stmt).if_false)
                ));
            }
            if right_result == rt::ok!(TypeOracle::GetVoidType()) {
                rt::ok!(CfgAssembler::Goto(Self::assembler(this), done_block));
            }
            if Type::IsNever(left_result) != Type::IsNever(right_result) {
                rt::large!(stream, stringstream);
                stringstream::ctor(stream);
                let _stream_2 = rt::guard(stream);
                {
                    rt::temp!(t_5, string);
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            (stream as *mut u8).add(16) as *mut ostream,
                            c"either both or neither branches in a constexpr if statement must reach their end at"
                                .as_ptr(),
                        ),
                        {
                            PositionAsString(t_5.p(), (*stmt).base.base.pos);
                            t_5.live()
                        },
                    )
                };
                {
                    rt::temp!(t_6, string);
                    {
                        ReportError_string({
                            stringstream::str__const(t_6.p(), stream);
                            t_6.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            if left_result != rt::ok!(TypeOracle::GetNeverType()) {
                CfgAssembler::Bind(Self::assembler(this), done_block);
            }
            left_result
        } else {
            let true_block: *mut Block = {
                rt::temp!(t_7, optional_Stack_const_Type_ptr);
                CfgAssembler::NewBlock(
                    Self::assembler(this),
                    {
                        optional_Stack_const_Type_ptr::__Cr_ctor_Stack_const_Type_ptr_ref_0_Stack_const_Type_ptr_ref_389_47031(t_7.p(), CfgAssembler::CurrentStack(Self::assembler(this)));
                        t_7.live()
                    },
                    IsDeferred((*stmt).if_true),
                )
            };
            let false_block: *mut Block = {
                rt::temp!(t_8, optional_Stack_const_Type_ptr);
                CfgAssembler::NewBlock(
                    Self::assembler(this),
                    {
                        optional_Stack_const_Type_ptr::__Cr_ctor_Stack_const_Type_ptr_ref_0_Stack_const_Type_ptr_ref_389_47031(t_8.p(), CfgAssembler::CurrentStack(Self::assembler(this)));
                        t_8.live()
                    },
                    (*stmt).if_false.to_bool()
                        && IsDeferred(*optional_Statement_ptr::__Cr_op_deref_e0d32(&raw mut (*stmt).if_false)),
                )
            };
            rt::ok!(Self::GenerateExpressionBranch(this, (*stmt).condition, true_block, false_block));
            let mut done_block = std::ptr::null_mut::<Block>();
            let mut live: bool = false;
            if has_else {
                done_block = CfgAssembler::NewBlock(
                    Self::assembler(this),
                    &mut rt::scoped(optional_Stack_const_Type_ptr::new(nullopt)).0,
                    false,
                );
            } else {
                done_block = false_block;
                live = true;
            }
            CfgAssembler::Bind(Self::assembler(this), true_block);
            let result = rt::ok!(Self::Visit_Statement_ptr(this, (*stmt).if_true));
            if result == rt::ok!(TypeOracle::GetVoidType()) {
                live = true;
                rt::ok!(CfgAssembler::Goto(Self::assembler(this), done_block));
            }
            if has_else {
                CfgAssembler::Bind(Self::assembler(this), false_block);
                let result = rt::ok!(Self::Visit_Statement_ptr(
                    this,
                    *optional_Statement_ptr::__Cr_op_deref_e0d32(&raw mut (*stmt).if_false)
                ));
                if result == rt::ok!(TypeOracle::GetVoidType()) {
                    live = true;
                    rt::ok!(CfgAssembler::Goto(Self::assembler(this), done_block));
                }
            }
            if live {
                CfgAssembler::Bind(Self::assembler(this), done_block);
            }
            if live { rt::ok!(TypeOracle::GetVoidType()) } else { rt::ok!(TypeOracle::GetNeverType()) }
        }
    }

    pub unsafe fn Visit_WhileStatement_ptr(this: *mut Self, stmt: *mut WhileStatement) -> *const Type {
        let body_block: *mut Block = {
            rt::temp!(t_1, optional_Stack_const_Type_ptr);
            CfgAssembler::NewBlock(
                Self::assembler(this),
                {
                    optional_Stack_const_Type_ptr::__Cr_ctor_Stack_const_Type_ptr_ref_0_Stack_const_Type_ptr_ref_389_47031(t_1.p(), CfgAssembler::CurrentStack(Self::assembler(this)));
                    t_1.live()
                },
                false,
            )
        };
        let exit_block: *mut Block = {
            rt::temp!(t_2, optional_Stack_const_Type_ptr);
            CfgAssembler::NewBlock(
                Self::assembler(this),
                {
                    optional_Stack_const_Type_ptr::__Cr_ctor_Stack_const_Type_ptr_ref_0_Stack_const_Type_ptr_ref_389_47031(t_2.p(), CfgAssembler::CurrentStack(Self::assembler(this)));
                    t_2.live()
                },
                false,
            )
        };
        let header_block = CfgAssembler::NewBlock(
            Self::assembler(this),
            &mut rt::scoped(optional_Stack_const_Type_ptr::new(nullopt)).0,
            false,
        );
        rt::ok!(CfgAssembler::Goto(Self::assembler(this), header_block));
        CfgAssembler::Bind(Self::assembler(this), header_block);
        rt::ok!(Self::GenerateExpressionBranch(this, (*stmt).condition, body_block, exit_block));
        CfgAssembler::Bind(Self::assembler(this), body_block);
        {
            rt::large!(activator, ImplementationVisitor_BreakContinueActivator);
            ImplementationVisitor_BreakContinueActivator::ctor(activator, exit_block, header_block);
            let _activator = rt::guard(activator);
            let body_result = rt::ok!(Self::Visit_Statement_ptr(this, (*stmt).body));
            if body_result != rt::ok!(TypeOracle::GetNeverType()) {
                rt::ok!(CfgAssembler::Goto(Self::assembler(this), header_block));
            }
        }
        CfgAssembler::Bind(Self::assembler(this), exit_block);
        rt::ok!(TypeOracle::GetVoidType())
    }

    pub unsafe fn Visit_BlockStatement_ptr(this: *mut Self, block: *mut BlockStatement) -> *const Type {
        let mut block_bindings = BlockBindings_LocalValue::new(ContextualVariable_6d75::Get());
        let _block_bindings = rt::guard(&raw mut block_bindings);
        let mut type_ = rt::ok!(TypeOracle::GetVoidType());
        let range_1: *mut vector_Statement_ptr = &raw mut (*block).statements;
        for s in rt::values(vector_Statement_ptr::begin(range_1).__i_, vector_Statement_ptr::end(range_1).__i_) {
            let mut source_position = rt::room!(ContextualVariable_e4cb_Scope);
            ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(
                &raw mut source_position,
                &raw mut (*s).base.pos,
            );
            let _source_position = rt::guard(&raw mut source_position);
            if Type::IsNever(type_) {
                {
                    torque_ReportError_i8_array_ref_i8_array_ref_95_ad178(
                        c"statement after non-returning statement".as_ptr() as *const [i8; 40],
                    );
                    return rt::nothing();
                };
            }
            let var_declaration = VarDeclarationStatement::DynamicCast(s as *mut AstNode);
            if !var_declaration.is_null() {
                type_ = rt::ok!(Self::Visit_VarDeclarationStatement_ptr_BlockBindings_Local(
                    this,
                    var_declaration,
                    &raw mut block_bindings
                ));
            } else {
                type_ = rt::ok!(Self::Visit_Statement_ptr(this, s));
            }
        }
        type_
    }

    pub unsafe fn Visit_DebugStatement_ptr(this: *mut Self, stmt: *mut DebugStatement) -> *const Type {
        let mut reason = rt::room!(string);
        string::ctor(&raw mut reason);
        let _reason = rt::guard(&raw mut reason);
        let mut return_type = std::ptr::null::<Type>();
        let mut kind: AbortInstruction_Kind = 0;
        match (*stmt).kind {
            debug_statement_kind::kUnreachable => {
                // Use the same string as in C++ to simplify fuzzer pattern-matching.
                string::op_assign_i8_ptr(&raw mut reason, *kUnreachableCodeMessage.p());
                return_type = rt::ok!(TypeOracle::GetNeverType());
                kind = abort_instruction_kind::kUnreachable;
            }
            debug_statement_kind::kDebug => {
                string::op_assign_i8_ptr(&raw mut reason, c"debug break".as_ptr());
                return_type = rt::ok!(TypeOracle::GetVoidType());
                kind = abort_instruction_kind::kDebugBreak;
            }
            _ => {}
        }
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, AbortInstruction);
            rt::temp!(t_3, Instruction);
            rt::ok!(CfgAssembler::Emit(Self::assembler(this), {
                *t_3.p() = Instruction::new_AbortInstruction({
                    AbortInstruction::ctor_Kind(t_1.p(), kind, {
                        string::ctor_0(t_2.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                        t_2.live()
                    });
                    t_1.live()
                });
                t_3.live()
            }));
        }
        return_type
    }
}

pub unsafe fn FormatAssertSource(ret: *mut string, str_: *const string) {
    // Replace all whitespace characters with a space character.
    let mut str_no_newlines = rt::room!(string);
    string::__Cr_ctor_string_ref_366d5(&raw mut str_no_newlines, str_);
    let _str_no_newlines = rt::guard(&raw mut str_no_newlines);
    replace_if___wrap_iter_i8_ptr_Lambda_i8(
        string::begin(&raw mut str_no_newlines),
        string::end(&raw mut str_no_newlines),
        FormatAssertSource_Lambda_1367 { _empty: 0 },
        &(b' ' as i8),
    );
    // str might include indentation, squash multiple space characters into one.
    string::ctor(ret);
    let _result = rt::guard(ret);
    unique_copy_1eb8(
        string::begin(&raw mut str_no_newlines),
        string::end(&raw mut str_no_newlines),
        back_inserter_string(ret),
        FormatAssertSource_Lambda_1373 { _empty: 0 },
    );
    _result.forget();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatAssertSource_Lambda_1367 {
    pub _empty: u8,
}

impl FormatAssertSource_Lambda_1367 {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u8) -> i32 { isspace(c as i32) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatAssertSource_Lambda_1373 {
    pub _empty: u8,
}

impl FormatAssertSource_Lambda_1373 {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i8, b: i8) -> bool { a as u8 == b' ' && b as u8 == b' ' }
}

impl ImplementationVisitor {
    pub unsafe fn Visit_AssertStatement_ptr(this: *mut Self, stmt: *mut AssertStatement) -> *const Type {
        if (*stmt).kind == assert_statement_assert_kind::kStaticAssert {
            let mut message = rt::room!(string);
            {
                rt::temp!(t_2, string);
                rt::temp!(t_1, string);
                rt::temp!(t_3, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                    &raw mut message,
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_1.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8(
                                    t_2.p(),
                                    c"static_assert(".as_ptr(),
                                    &raw const (*stmt).source,
                                );
                                t_2.live()
                            },
                            c") at ".as_ptr(),
                        );
                        t_1.live()
                    },
                    {
                        ToString_SourcePosition_ref(t_3.p(), &raw mut (*stmt).base.base.pos);
                        t_3.live()
                    },
                );
            }
            let _message = rt::guard(&raw mut message);
            {
                rt::temp!(t_7, [string; 2]);
                rt::temp!(t_6, vector_string);
                rt::temp!(t_9, string);
                rt::temp!(t_5, QualifiedName);
                rt::temp!(t_15, string);
                rt::temp!(t_14, string);
                rt::temp!(t_12, [VisitResult; 2]);
                rt::temp!(t_10, Arguments);
                rt::temp!(t_16, vector_const_Type_ptr);
                rt::temp!(t_4, VisitResult);
                rt::ok!(Self::GenerateCall_QualifiedName_ref(
                    t_4.p(),
                    this,
                    {
                        QualifiedName::ctor_vector_string(
                            t_5.p(),
                            {
                                vector_string::__Cr_ctor_initializer_list_string_bb016(
                                    t_6.p(),
                                    initializer_list_string {
                                        __begin_: {
                                            {
                                                let a_8 = t_7.p() as *mut string;
                                                string::ctor_0(a_8, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                                                string::ctor_0(
                                                    a_8.add(1),
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator_i8),
                                                );
                                            }
                                            t_7.live()
                                        } as *const string,
                                        __size_: 2,
                                    },
                                );
                                t_6.live()
                            },
                            {
                                string::ctor_0(t_9.p(), *STATIC_ASSERT_MACRO_STRING.p(), rt::zeroed!(allocator_i8));
                                t_9.live()
                            },
                        );
                        t_5.live()
                    },
                    {
                        {
                            let v_11 = t_10.p();
                            VisitResultVector::ctor_initializer_list_VisitResult(
                                &raw mut (*v_11).parameters,
                                initializer_list_VisitResult {
                                    __begin_: {
                                        {
                                            let a_13 = t_12.p() as *mut VisitResult;
                                            rt::ok!(Self::Visit_Expression_ptr(a_13, this, (*stmt).expression));
                                            let _part_3 = rt::part(a_13);
                                            VisitResult::ctor_Type_ptr_string_ref(
                                                a_13.add(1),
                                                rt::ok!(TypeOracle::GetConstexprStringType()),
                                                {
                                                    ConstexprString(t_14.p(), {
                                                        StringLiteralQuote(t_15.p(), &raw const message);
                                                        t_15.live()
                                                    });
                                                    t_14.live()
                                                },
                                            );
                                        }
                                        t_12.live()
                                    } as *const VisitResult,
                                    __size_: 2,
                                },
                            );
                            (*v_11).labels = vector_Binding_LocalLabel_ptr::new();
                        }
                        t_10.live()
                    },
                    {
                        *t_16.p() = vector_const_Type_ptr::new();
                        t_16.live()
                    },
                    false
                ));
                t_4.live()
            };
            return rt::ok!(TypeOracle::GetVoidType());
        }
        let do_check: bool =
            (*stmt).kind != assert_statement_assert_kind::kDcheck || GlobalContext::force_assert_statements();
        let mut resume_block = std::ptr::null_mut::<Block>();
        if !do_check {
            let unreachable_block: *mut Block = {
                rt::temp!(t_17, optional_Stack_const_Type_ptr);
                CfgAssembler::NewBlock(
                    Self::assembler(this),
                    {
                        optional_Stack_const_Type_ptr::__Cr_ctor_Stack_const_Type_ptr_ref_0_Stack_const_Type_ptr_ref_389_47031(t_17.p(), CfgAssembler::CurrentStack(Self::assembler(this)));
                        t_17.live()
                    },
                    false,
                )
            };
            {
                rt::temp!(t_18, optional_Stack_const_Type_ptr);
                resume_block = CfgAssembler::NewBlock(
                    Self::assembler(this),
                    {
                        optional_Stack_const_Type_ptr::__Cr_ctor_Stack_const_Type_ptr_ref_0_Stack_const_Type_ptr_ref_389_47031(t_18.p(), CfgAssembler::CurrentStack(Self::assembler(this)));
                        t_18.live()
                    },
                    false,
                );
            }
            rt::ok!(CfgAssembler::Goto(Self::assembler(this), resume_block));
            CfgAssembler::Bind(Self::assembler(this), unreachable_block);
        }
        // CSA_DCHECK & co. are not used here on purpose for two reasons. First,
        // Torque allows and handles two types of expressions in the if protocol
        // automagically, ones that return TNode<BoolT> and those that use the
        // BranchIf(..., Label* true, Label* false) idiom. Because the machinery to
        // handle this is embedded in the expression handling and to it's not
        // possible to make the decision to use CSA_DCHECK or CSA_DCHECK_BRANCH
        // isn't trivial up-front. Secondly, on failure, the assert text should be
        // the corresponding Torque code, not the -gen.cc code, which would be the
        // case when using CSA_DCHECK_XXX.
        let true_block: *mut Block = {
            rt::temp!(t_19, optional_Stack_const_Type_ptr);
            CfgAssembler::NewBlock(
                Self::assembler(this),
                {
                    optional_Stack_const_Type_ptr::__Cr_ctor_Stack_const_Type_ptr_ref_0_Stack_const_Type_ptr_ref_389_47031(t_19.p(), CfgAssembler::CurrentStack(Self::assembler(this)));
                    t_19.live()
                },
                false,
            )
        };
        let false_block: *mut Block = {
            rt::temp!(t_20, optional_Stack_const_Type_ptr);
            CfgAssembler::NewBlock(
                Self::assembler(this),
                {
                    optional_Stack_const_Type_ptr::__Cr_ctor_Stack_const_Type_ptr_ref_0_Stack_const_Type_ptr_ref_389_47031(t_20.p(), CfgAssembler::CurrentStack(Self::assembler(this)));
                    t_20.live()
                },
                true,
            )
        };
        rt::ok!(Self::GenerateExpressionBranch(this, (*stmt).expression, true_block, false_block));
        CfgAssembler::Bind(Self::assembler(this), false_block);
        {
            rt::temp!(t_24, string);
            rt::temp!(t_23, string);
            rt::temp!(t_22, string);
            rt::temp!(t_21, AbortInstruction);
            rt::temp!(t_25, Instruction);
            rt::ok!(CfgAssembler::Emit(Self::assembler(this), {
                *t_25.p() = Instruction::new_AbortInstruction({
                    AbortInstruction::ctor_Kind(t_21.p(), abort_instruction_kind::kAssertionFailure, {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_22.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_3740(t_23.p(), c"Torque assert '".as_ptr(), {
                                    FormatAssertSource(t_24.p(), &raw const (*stmt).source);
                                    t_24.live()
                                });
                                t_23.live()
                            },
                            c"' failed".as_ptr(),
                        );
                        t_22.live()
                    });
                    t_21.live()
                });
                t_25.live()
            }));
        }
        CfgAssembler::Bind(Self::assembler(this), true_block);
        if !do_check {
            CfgAssembler::Bind(Self::assembler(this), resume_block);
        }
        rt::ok!(TypeOracle::GetVoidType())
    }

    pub unsafe fn Visit_ExpressionStatement_ptr(this: *mut Self, stmt: *mut ExpressionStatement) -> *const Type {
        let type_: *const Type = {
            rt::temp!(t_1, VisitResult);
            VisitResult::type_({
                rt::ok!(Self::Visit_Expression_ptr(t_1.p(), this, (*stmt).expression));
                t_1.live()
            })
        };
        if Type::IsNever(type_) { type_ } else { rt::ok!(TypeOracle::GetVoidType()) }
    }

    pub unsafe fn Visit_ReturnStatement_ptr(this: *mut Self, stmt: *mut ReturnStatement) -> *const Type {
        let current_callable = *ContextualVariable_CurrentCallable_Callable_ptr::Get();
        if Type::IsNever((*Callable::signature(current_callable)).return_type) {
            rt::large!(s, stringstream);
            stringstream::ctor(s);
            let _s = rt::guard(s);
            op_shl_char_traits_i8_i8_ptr(
                (s as *mut u8).add(16) as *mut ostream,
                c"cannot return from a function with return type never".as_ptr(),
            );
            {
                rt::temp!(t_1, string);
                {
                    ReportError_string({
                        stringstream::str__const(t_1.p(), s);
                        t_1.live()
                    });
                    return rt::nothing();
                }
            }
        }
        let end: *mut LocalLabel = {
            rt::temp!(t_2, string);
            (if Declarable::IsMacro(current_callable as *const Declarable) {
                rt::ok!(Self::LookupLabel(this, {
                    string::ctor_0(t_2.p(), *kMacroEndLabelName.p(), rt::zeroed!(allocator_i8));
                    t_2.live()
                }))
            } else {
                std::ptr::null_mut::<Binding_LocalLabel>()
            }) as *mut LocalLabel
        };
        if Callable::HasReturnValue(current_callable) {
            if !(*stmt).value.to_bool() {
                rt::large!(s, stringstream);
                stringstream::ctor(s);
                let _s_2 = rt::guard(s);
                rt::ok!(op_shl(
                    op_shl_char_traits_i8_i8_ptr(
                        (s as *mut u8).add(16) as *mut ostream,
                        c"return expression needs to be specified for a return type of ".as_ptr()
                    ),
                    (*Callable::signature(current_callable)).return_type
                ));
                {
                    rt::temp!(t_3, string);
                    {
                        ReportError_string({
                            stringstream::str__const(t_3.p(), s);
                            t_3.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            let mut expression_result = rt::room!(VisitResult);
            rt::ok!(Self::Visit_Expression_ptr(
                &raw mut expression_result,
                this,
                *optional_Expression_ptr::op_deref(&raw mut (*stmt).value)
            ));
            let _expression_result = rt::guard(&raw mut expression_result);
            let mut return_result = rt::room!(VisitResult);
            {
                rt::temp!(t_4, VisitResult);
                rt::ok!(Self::GenerateImplicitConvert(
                    &raw mut return_result,
                    this,
                    (*Callable::signature(current_callable)).return_type,
                    {
                        VisitResult::torque_ctor_VisitResult_ref_dcf38(t_4.p(), &raw const expression_result);
                        t_4.live()
                    }
                ));
            }
            let _return_result = rt::guard(&raw mut return_result);
            if Declarable::IsMacro(current_callable as *const Declarable) {
                if VisitResult::IsOnStack(&raw const return_result) {
                    let return_value_range = rt::ok!(Self::GenerateLabelGoto(
                        this,
                        end,
                        optional_StackRange::__Cr_new_StackRange_ref_0_StackRange_ref_389_bdb59(
                            *VisitResult::stack_range(&raw const return_result)
                        )
                    ));
                    {
                        rt::temp!(t_5, VisitResult);
                        Self::SetReturnValue(this, {
                            VisitResult::ctor_Type_ptr_StackRange(
                                t_5.p(),
                                VisitResult::type_(&raw const return_result),
                                return_value_range,
                            );
                            t_5.live()
                        });
                    }
                } else {
                    rt::ok!(Self::GenerateLabelGoto(this, end, optional_StackRange::new()));
                    {
                        rt::temp!(t_6, VisitResult);
                        Self::SetReturnValue(this, {
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(t_6.p(), &raw const return_result);
                            t_6.live()
                        });
                    }
                }
            } else if Declarable::IsBuiltin(current_callable as *const Declarable) {
                rt::ok!(CfgAssembler::Emit(
                    Self::assembler(this),
                    &mut rt::scoped(Instruction::new_ReturnInstruction(
                        &mut rt::scoped(ReturnInstruction::new(rt::ok!(LoweredSlotCount(
                            (*Callable::signature(current_callable)).return_type
                        ))))
                        .0
                    ))
                    .0
                ));
            } else {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        } else {
            if (*stmt).value.to_bool() {
                rt::large!(s, stringstream);
                stringstream::ctor(s);
                let _s_3 = rt::guard(s);
                op_shl_char_traits_i8_i8_ptr(
                    (s as *mut u8).add(16) as *mut ostream,
                    c"return expression can't be specified for a void or never return type".as_ptr(),
                );
                {
                    rt::temp!(t_7, string);
                    {
                        ReportError_string({
                            stringstream::str__const(t_7.p(), s);
                            t_7.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            rt::ok!(Self::GenerateLabelGoto(this, end, optional_StackRange::new()));
        }
        Callable::IncrementReturns(current_callable);
        rt::ok!(TypeOracle::GetNeverType())
    }

    pub unsafe fn Visit_TryLabelExpression_ptr(ret: *mut VisitResult, this: *mut Self, expr: *mut TryLabelExpression) {
        let parameter_count = vector_Identifier_ptr::size(&raw const (*(*expr).label_block).parameters.names);
        let mut parameters = vector_VisitResult::new();
        let _parameters = rt::guard(&raw mut parameters);
        let mut label_block: *mut Block = std::ptr::null_mut::<Block>();
        let done_block = CfgAssembler::NewBlock(
            Self::assembler(this),
            &mut rt::scoped(optional_Stack_const_Type_ptr::new(nullopt)).0,
            false,
        );
        *ret = VisitResult::new();
        let _try_result = rt::guard(ret);
        {
            let mut source_position = rt::room!(ContextualVariable_e4cb_Scope);
            ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(
                &raw mut source_position,
                &raw mut (*(*expr).label_block).base.pos,
            );
            let _source_position = rt::guard(&raw mut source_position);
            if (*(*expr).label_block).parameters.has_varargs {
                {
                    torque_ReportError_i8_array_ref_i8_array_ref_95_b8671(
                        c"cannot use ... for label parameters".as_ptr() as *const [i8; 36],
                    );
                    return rt::nothing();
                };
            }
            let mut label_input_stack = rt::room!(Stack_const_Type_ptr);
            Stack_const_Type_ptr::ctor(&raw mut label_input_stack, CfgAssembler::CurrentStack(Self::assembler(this)));
            let _label_input_stack = rt::guard(&raw mut label_input_stack);
            let mut parameter_types = vector_const_Type_ptr::new();
            let _parameter_types = rt::guard(&raw mut parameter_types);
            for i in 0..parameter_count {
                let type_ = rt::ok!(TypeVisitor::ComputeType(*vector_TypeExpression_ptr::op_index(
                    &raw mut (*(*expr).label_block).parameters.types,
                    i
                )));
                vector_const_Type_ptr::__Cr_push_back_Type_ptr_ref_ab727(&raw mut parameter_types, &raw const type_);
                if ((**(type_ as *const *const Type_vtable)).IsConstexpr)(type_) {
                    {
                        torque_ReportError_i8_array_ref_i8_array_ref_95_8adac(
                            c"no constexpr type allowed for label arguments".as_ptr() as *const [i8; 46],
                        );
                        return rt::nothing();
                    };
                }
                let range: StackRange = {
                    rt::temp!(t_1, vector_const_Type_ptr);
                    Stack_const_Type_ptr::PushMany(&raw mut label_input_stack, {
                        rt::ok!(LowerType(t_1.p(), type_));
                        t_1.live()
                    })
                };
                {
                    rt::temp!(t_2, VisitResult);
                    vector_VisitResult::__Cr_push_back_VisitResult_ref_49d48(&raw mut parameters, {
                        VisitResult::ctor_Type_ptr_StackRange(t_2.p(), type_, range);
                        t_2.live()
                    });
                }
            }
            {
                rt::temp!(t_3, optional_Stack_const_Type_ptr);
                label_block = CfgAssembler::NewBlock(
                    Self::assembler(this),
                    {
                        optional_Stack_const_Type_ptr::__Cr_ctor_Stack_const_Type_ptr_ref_0_Stack_const_Type_ptr_ref_389_5119f(t_3.p(), &raw mut label_input_stack);
                        t_3.live()
                    },
                    IsDeferred((*(*expr).label_block).body),
                );
            }
            let mut label_binding = rt::room!(Binding_LocalLabel);
            Binding_LocalLabel::ctor_LocalLabel_Identifier_ptr(
                &raw mut label_binding,
                ContextualVariable_b6f4::Get(),
                (*(*expr).label_block).label,
                &mut rt::scoped(LocalLabel::new_Block_ptr(
                    label_block,
                    &mut rt::scoped(vector_const_Type_ptr::new_vector_const_Type_ptr_ref(&raw mut parameter_types)).0,
                ))
                .0,
            );
            let _label_binding = rt::guard(&raw mut label_binding);
            // Visit try
            let mut stack_scope = ImplementationVisitor_StackScope::new(this);
            let _stack_scope = rt::guard(&raw mut stack_scope);
            {
                rt::temp!(t_4, VisitResult);
                VisitResult::torque_op_assign_VisitResult_ref_6850e(ret, {
                    rt::ok!(Self::Visit_Expression_ptr(t_4.p(), this, (*expr).try_expression));
                    t_4.live()
                })
            };
            if VisitResult::type_(ret) != rt::ok!(TypeOracle::GetNeverType()) {
                {
                    rt::temp!(t_6, VisitResult);
                    rt::temp!(t_5, VisitResult);
                    VisitResult::torque_op_assign_VisitResult_ref_6850e(ret, {
                        rt::ok!(ImplementationVisitor_StackScope::Yield(t_5.p(), &raw mut stack_scope, {
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(t_6.p(), ret);
                            t_6.live()
                        }));
                        t_5.live()
                    })
                };
                rt::ok!(CfgAssembler::Goto(Self::assembler(this), done_block));
            }
        }
        // Visit and output the code for the label block. If the label block falls
        // through, then the try must not return a value. Also, if the try doesn't
        // fall through, but the label does, then overall the try-label block
        // returns type void.
        CfgAssembler::Bind(Self::assembler(this), label_block);
        let mut label_result = std::ptr::null::<Type>();
        {
            let mut parameter_bindings = BlockBindings_LocalValue::new(ContextualVariable_6d75::Get());
            let _parameter_bindings = rt::guard(&raw mut parameter_bindings);
            for i in 0..parameter_count {
                let name = *vector_Identifier_ptr::op_index(&raw mut (*(*expr).label_block).parameters.names, i);
                {
                    rt::temp!(t_9, VisitResult);
                    rt::temp!(t_10, string);
                    rt::large_temp!(t_8, LocationReference);
                    rt::large_temp!(t_7, LocalValue);
                    rt::ok!(BlockBindings_LocalValue::Add_Identifier_ptr(
                        &raw mut parameter_bindings,
                        name,
                        {
                            LocalValue::ctor_LocationReference(t_7.p(), {
                                LocationReference::Temporary(
                                    t_8.p(),
                                    {
                                        VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                            t_9.p(),
                                            vector_VisitResult::op_index(&raw mut parameters, i),
                                        );
                                        t_9.live()
                                    },
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8(
                                            t_10.p(),
                                            c"parameter ".as_ptr(),
                                            &raw const (*name).value,
                                        );
                                        t_10.live()
                                    },
                                );
                                t_8.live()
                            });
                            t_7.live()
                        },
                        false
                    ))
                };
            }
            label_result = rt::ok!(Self::Visit_Statement_ptr(this, (*(*expr).label_block).body));
        }
        if !Type::IsVoidOrNever(VisitResult::type_(ret)) && Type::IsVoid(label_result) {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_984ff(
                    c"otherwise clauses cannot fall through in a non-void expression".as_ptr() as *const [i8; 63],
                );
                return rt::nothing();
            };
        }
        if label_result != rt::ok!(TypeOracle::GetNeverType()) {
            rt::ok!(CfgAssembler::Goto(Self::assembler(this), done_block));
        }
        if Type::IsVoid(label_result) && Type::IsNever(VisitResult::type_(ret)) {
            {
                rt::temp!(t_11, VisitResult);
                VisitResult::torque_op_assign_VisitResult_ref_6850e(ret, {
                    VisitResult::ctor_Type_ptr_StackRange(
                        t_11.p(),
                        rt::ok!(TypeOracle::GetVoidType()),
                        *VisitResult::stack_range(ret),
                    );
                    t_11.live()
                })
            };
        }
        if !Type::IsNever(VisitResult::type_(ret)) {
            CfgAssembler::Bind(Self::assembler(this), done_block);
        }
        _try_result.forget();
    }

    pub unsafe fn Visit_StatementExpression_ptr(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut StatementExpression,
    ) {
        VisitResult::ctor_Type_ptr_StackRange(
            ret,
            rt::ok!(Self::Visit_Statement_ptr(this, (*expr).statement)),
            CfgAssembler::TopRange(Self::assembler(this), 0),
        );
    }

    pub unsafe fn VisitInitializerResults(
        ret: *mut InitializerResults,
        this: *mut Self,
        class_type: *const ClassType,
        initializers: *const vector_NameAndExpression,
    ) {
        InitializerResults::ctor(ret);
        let _result = rt::guard(ret);
        for initializer in rt::each(
            vector_NameAndExpression::begin_const(initializers).__i_,
            vector_NameAndExpression::end_const(initializers).__i_,
        ) {
            vector_Identifier_ptr::__Cr_push_back_Identifier_ptr_ref_d53c0(
                &raw mut (*ret).names,
                &raw const (*initializer).name,
            );
            let mut e = (*initializer).expression;
            let field: *const Field = rt::ok!(AggregateType::LookupField(
                class_type as *const AggregateType,
                &raw const (*(*initializer).name).value
            ));
            let has_index = __optional_storage_base_ClassFieldIndexInfo::has_value(
                &raw const (*field).index.base.base.base.base.base,
            );
            let s = SpreadExpression::DynamicCast(e as *mut AstNode);
            if !s.is_null() {
                if !has_index {
                    {
                        ReportError_i8_array_ref_235b(
                            c"spread expressions can only be used to initialize indexed class fields ('".as_ptr()
                                as *const [i8; 74],
                            &raw mut (*(*initializer).name).value,
                            c"' is not)".as_ptr() as *const [i8; 10],
                        );
                        return rt::nothing();
                    };
                }
                e = (*s).spreadee;
            } else if has_index {
                {
                    ReportError_i8_array_ref_78d3(
                        c"the indexed class field '".as_ptr() as *const [i8; 26],
                        &raw mut (*(*initializer).name).value,
                        c"' must be initialized with a spread operator".as_ptr() as *const [i8; 45],
                    );
                    return rt::nothing();
                };
            }
            {
                rt::temp!(t_1, VisitResult);
                rt::ok!(Self::Visit_Expression_ptr(t_1.p(), this, e));
                let a_2 = t_1.live();
                VisitResult::torque_op_assign_VisitResult_ref_6850e(
                    map_string_VisitResult::op_index(
                        &raw mut (*ret).field_value_map,
                        &raw const (*field).name_and_type.name,
                    ),
                    a_2,
                )
            };
        }
        _result.forget();
    }

    pub unsafe fn GenerateFieldReference(
        ret: *mut LocationReference,
        this: *mut Self,
        object: *mut VisitResult,
        field: *const Field,
        class_type: *const ClassType,
        treat_optional_as_indexed: bool,
    ) {
        if __optional_storage_base_ClassFieldIndexInfo::has_value(&raw const (*field).index.base.base.base.base.base) {
            rt::large!(slice, LocationReference);
            {
                rt::temp!(t_2, string);
                rt::temp!(t_5, [VisitResult; 1]);
                rt::temp!(t_3, Arguments);
                rt::temp!(t_7, vector_const_Type_ptr);
                rt::temp!(t_1, VisitResult);
                LocationReference::HeapSlice(slice, {
                    rt::ok!(Self::GenerateCall(
                        t_1.p(),
                        this,
                        {
                            ClassType::GetSliceMacroName(t_2.p(), class_type, field);
                            t_2.live()
                        },
                        {
                            {
                                let v_4 = t_3.p();
                                VisitResultVector::ctor_initializer_list_VisitResult(
                                    &raw mut (*v_4).parameters,
                                    initializer_list_VisitResult {
                                        __begin_: {
                                            let a_6 = t_5.p() as *mut VisitResult;
                                            VisitResult::torque_ctor_VisitResult_ref_dcf38(a_6, object);
                                            t_5.live()
                                        } as *const VisitResult,
                                        __size_: 1,
                                    },
                                );
                                (*v_4).labels = vector_Binding_LocalLabel_ptr::new();
                            }
                            t_3.live()
                        },
                        {
                            *t_7.p() = vector_const_Type_ptr::new();
                            t_7.live()
                        },
                        false
                    ));
                    t_1.live()
                });
            }
            let _slice = rt::guard(slice);
            if (*optional_ClassFieldIndexInfo::op_arrow_const(&raw const (*field).index)).optional
                && !treat_optional_as_indexed
            {
                // This field was declared using optional syntax, so any reference to it
                // is implicitly a reference to the first item.
                {
                    rt::large_temp!(t_8, LocationReference);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, VisitResult);
                    rt::ok!(Self::GenerateReferenceToItemInHeapSlice(
                        ret,
                        this,
                        {
                            LocationReference::torque_ctor_LocationReference_ref_27d21(t_8.p(), slice);
                            t_8.live()
                        },
                        {
                            VisitResult::ctor_Type_ptr_string_ref(t_9.p(), rt::ok!(TypeOracle::GetConstInt31Type()), {
                                string::ctor_0(t_10.p(), c"0".as_ptr(), rt::zeroed!(allocator_i8));
                                t_10.live()
                            });
                            t_9.live()
                        }
                    ));
                }
                return;
            } else {
                LocationReference::torque_ctor_LocationReference_ref_5a2c3(ret, slice);
                return;
            }
        }
        let mut result_range = CfgAssembler::TopRange(Self::assembler(this), 0);
        {
            rt::temp!(t_11, VisitResult);
            StackRange::Extend(
                &raw mut result_range,
                *VisitResult::stack_range({
                    rt::ok!(Self::GenerateCopy(t_11.p(), this, object));
                    t_11.live()
                }),
            );
        }
        let mut offset = rt::room!(VisitResult);
        {
            rt::temp!(t_12, string);
            VisitResult::ctor_Type_ptr_string_ref(&raw mut offset, rt::ok!(TypeOracle::GetConstInt31Type()), {
                torque_ToString_usize_ref_usize_ref_40_c790d(
                    t_12.p(),
                    optional_usize::__Cr_op_deref_const_9e2d4(&raw const (*field).offset),
                );
                t_12.live()
            });
        }
        let _offset = rt::guard(&raw mut offset);
        {
            rt::temp!(t_14, VisitResult);
            rt::temp!(t_13, VisitResult);
            VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut offset, {
                rt::ok!(Self::GenerateImplicitConvert(t_13.p(), this, rt::ok!(TypeOracle::GetIntPtrType()), {
                    VisitResult::torque_ctor_VisitResult_ref_dcf38(t_14.p(), &raw const offset);
                    t_14.live()
                }));
                t_13.live()
            })
        };
        StackRange::Extend(&raw mut result_range, *VisitResult::stack_range(&raw const offset));
        let type_ = rt::ok!(TypeOracle::GetReferenceType((*field).name_and_type.type_, (*field).const_qualified));
        {
            rt::temp!(t_15, VisitResult);
            LocationReference::HeapReference(
                ret,
                {
                    VisitResult::ctor_Type_ptr_StackRange(t_15.p(), type_, result_range);
                    t_15.live()
                },
                (*field).synchronization,
            );
        }
    }

    // This is used to generate field references during initialization, where we can
    // reuse the offsets used for computing the allocation size.
    pub unsafe fn GenerateFieldReferenceForInit(
        ret: *mut LocationReference,
        this: *mut Self,
        object: *mut VisitResult,
        field: *const Field,
        layout: *const LayoutForInitialization,
    ) {
        let mut result_range = CfgAssembler::TopRange(Self::assembler(this), 0);
        {
            rt::temp!(t_1, VisitResult);
            StackRange::Extend(
                &raw mut result_range,
                *VisitResult::stack_range({
                    rt::ok!(Self::GenerateCopy(t_1.p(), this, object));
                    t_1.live()
                }),
            );
        }
        let mut offset = rt::room!(VisitResult);
        {
            rt::temp!(t_2, VisitResult);
            rt::ok!(Self::GenerateImplicitConvert(&raw mut offset, this, rt::ok!(TypeOracle::GetIntPtrType()), {
                VisitResult::torque_ctor_VisitResult_ref_dcf38(
                    t_2.p(),
                    map_string_VisitResult::at(&raw const (*layout).offsets, &raw const (*field).name_and_type.name),
                );
                t_2.live()
            }));
        }
        let _offset = rt::guard(&raw mut offset);
        StackRange::Extend(&raw mut result_range, *VisitResult::stack_range(&raw const offset));
        if optional_ClassFieldIndexInfo::to_bool(&raw const (*field).index) {
            let mut length = rt::room!(VisitResult);
            rt::ok!(Self::GenerateCopy(
                &raw mut length,
                this,
                map_string_VisitResult::at(&raw const (*layout).array_lengths, &raw const (*field).name_and_type.name)
            ));
            let _length = rt::guard(&raw mut length);
            StackRange::Extend(&raw mut result_range, *VisitResult::stack_range(&raw const length));
            let slice_type = rt::ok!(TypeOracle::GetMutableSliceType((*field).name_and_type.type_));
            {
                rt::temp!(t_3, VisitResult);
                LocationReference::HeapSlice(ret, {
                    VisitResult::ctor_Type_ptr_StackRange(t_3.p(), slice_type, result_range);
                    t_3.live()
                });
            }
        } else {
            // Const fields are writable during initialization.
            let mut heap_reference = rt::room!(VisitResult);
            VisitResult::ctor_Type_ptr_StackRange(
                &raw mut heap_reference,
                rt::ok!(TypeOracle::GetMutableReferenceType((*field).name_and_type.type_)),
                result_range,
            );
            let _heap_reference = rt::guard(&raw mut heap_reference);
            {
                rt::temp!(t_4, VisitResult);
                LocationReference::HeapReference(
                    ret,
                    {
                        VisitResult::torque_ctor_VisitResult_ref_dcf38(t_4.p(), &raw const heap_reference);
                        t_4.live()
                    },
                    field_synchronization::kNone,
                );
            }
        }
    }

    pub unsafe fn InitializeClass(
        this: *mut Self,
        class_type: *const ClassType,
        allocate_result: *mut VisitResult,
        initializer_results: *const InitializerResults,
        layout: *const LayoutForInitialization,
    ) {
        let super_ = ClassType::GetSuperClass(class_type);
        if !super_.is_null() {
            {
                rt::temp!(t_1, VisitResult);
                rt::ok!(Self::InitializeClass(
                    this,
                    super_,
                    {
                        VisitResult::torque_ctor_VisitResult_ref_dcf38(t_1.p(), allocate_result);
                        t_1.live()
                    },
                    initializer_results,
                    layout
                ));
            }
        }
        let range_1: *const vector_Field = rt::ok!(AggregateType::fields(class_type as *const AggregateType));
        for f in rt::each(vector_Field::begin_const(range_1).__i_, vector_Field::end_const(range_1).__i_) {
            // Support optional padding fields.
            if Type::IsVoid((*f).name_and_type.type_) {
                continue;
            }
            let mut initializer_value = rt::room!(VisitResult);
            VisitResult::torque_ctor_VisitResult_ref_dcf38(
                &raw mut initializer_value,
                map_string_VisitResult::at(
                    &raw const (*initializer_results).field_value_map,
                    &raw const (*f).name_and_type.name,
                ),
            );
            let _initializer_value = rt::guard(&raw mut initializer_value);
            rt::large!(field, LocationReference);
            {
                rt::temp!(t_2, VisitResult);
                rt::ok!(Self::GenerateFieldReferenceForInit(
                    field,
                    this,
                    {
                        VisitResult::torque_ctor_VisitResult_ref_dcf38(t_2.p(), allocate_result);
                        t_2.live()
                    },
                    f,
                    layout
                ));
            }
            let _field = rt::guard(field);
            if optional_ClassFieldIndexInfo::to_bool(&raw const (*f).index) {
                let mut slice = rt::room!(VisitResult);
                VisitResult::torque_ctor_VisitResult_ref_dcf38(
                    &raw mut slice,
                    LocationReference::GetVisitResult(field),
                );
                let _slice = rt::guard(&raw mut slice);
                {
                    rt::temp!(t_6, [string; 1]);
                    rt::temp!(t_5, vector_string);
                    rt::temp!(t_8, string);
                    rt::temp!(t_4, QualifiedName);
                    rt::temp!(t_11, [VisitResult; 2]);
                    rt::temp!(t_9, Arguments);
                    rt::temp!(t_13, vector_const_Type_ptr);
                    rt::temp!(t_3, VisitResult);
                    rt::ok!(Self::GenerateCall_QualifiedName_ref(
                        t_3.p(),
                        this,
                        {
                            QualifiedName::ctor_vector_string(
                                t_4.p(),
                                {
                                    vector_string::__Cr_ctor_initializer_list_string_bb016(
                                        t_5.p(),
                                        initializer_list_string {
                                            __begin_: {
                                                let a_7 = t_6.p() as *mut string;
                                                string::ctor_0(
                                                    a_7,
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator_i8),
                                                );
                                                t_6.live()
                                            } as *const string,
                                            __size_: 1,
                                        },
                                    );
                                    t_5.live()
                                },
                                {
                                    string::ctor_0(
                                        t_8.p(),
                                        c"InitializeFieldsFromIterator".as_ptr(),
                                        rt::zeroed!(allocator_i8),
                                    );
                                    t_8.live()
                                },
                            );
                            t_4.live()
                        },
                        {
                            {
                                let v_10 = t_9.p();
                                VisitResultVector::ctor_initializer_list_VisitResult(
                                    &raw mut (*v_10).parameters,
                                    initializer_list_VisitResult {
                                        __begin_: {
                                            {
                                                let a_12 = t_11.p() as *mut VisitResult;
                                                VisitResult::torque_ctor_VisitResult_ref_dcf38(a_12, &raw const slice);
                                                VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                                    a_12.add(1),
                                                    &raw const initializer_value,
                                                );
                                            }
                                            t_11.live()
                                        } as *const VisitResult,
                                        __size_: 2,
                                    },
                                );
                                (*v_10).labels = vector_Binding_LocalLabel_ptr::new();
                            }
                            t_9.live()
                        },
                        {
                            *t_13.p() = vector_const_Type_ptr::new();
                            t_13.live()
                        },
                        false
                    ));
                    t_3.live()
                };
            } else {
                rt::ok!(Self::GenerateAssignToLocation(this, field, &raw const initializer_value));
            }
        }
    }

    pub unsafe fn GenerateArrayLength_Expression_ptr(
        ret: *mut VisitResult,
        this: *mut Self,
        array_length: *mut Expression,
        nspace: *mut Namespace,
        bindings: *const map_string_LocalValue,
    ) {
        let mut stack_scope = ImplementationVisitor_StackScope::new(this);
        let _stack_scope = rt::guard(&raw mut stack_scope);
        let mut pos_scope = rt::room!(ContextualVariable_e4cb_Scope);
        ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(
            &raw mut pos_scope,
            &raw mut (*array_length).base.pos,
        );
        let _pos_scope = rt::guard(&raw mut pos_scope);
        // Switch to the namespace where the class was declared.
        let mut current_scope_scope = rt::room!(ContextualVariable_CurrentScope_Scope_ptr_Scope);
        ContextualVariable_CurrentScope_Scope_ptr_Scope::ctor_Namespace_ptr_ref(&raw mut current_scope_scope, nspace);
        let _current_scope_scope = rt::guard(&raw mut current_scope_scope);
        // Reset local bindings and install local binding for the preceding fields.
        let mut bindings_managers_scope = rt::room!(ImplementationVisitor_BindingsManagersScope);
        ImplementationVisitor_BindingsManagersScope::ctor(&raw mut bindings_managers_scope);
        let _bindings_managers_scope = rt::guard(&raw mut bindings_managers_scope);
        let mut field_bindings = BlockBindings_LocalValue::new(ContextualVariable_6d75::Get());
        let _field_bindings = rt::guard(&raw mut field_bindings);
        let mut begin_1 = map_string_LocalValue::begin(bindings);
        let end_1 = map_string_LocalValue::end(bindings);
        while op_ne___map_const_iterator_12b0_ref(begin_1, end_1) {
            let p: *const pair_const_string_LocalValue = __map_const_iterator_12b0::op_deref(&raw const begin_1);
            {
                rt::temp!(t_1, string);
                rt::large_temp!(t_2, LocalValue);
                rt::ok!(BlockBindings_LocalValue::Add(
                    &raw mut field_bindings,
                    {
                        string::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const (*p).first);
                        t_1.live()
                    },
                    {
                        LocalValue::torque_ctor_LocalValue_ref_8a30b(t_2.p(), &raw const (*p).second);
                        t_2.live()
                    },
                    true
                ))
            };
            __map_const_iterator_12b0::op_inc(&raw mut begin_1);
        }
        let mut length = rt::room!(VisitResult);
        rt::ok!(Self::Visit_Expression_ptr(&raw mut length, this, array_length));
        let _length = rt::guard(&raw mut length);
        let mut converted_length = rt::room!(VisitResult);
        {
            rt::temp!(t_3, string);
            rt::temp!(t_6, [VisitResult; 1]);
            rt::temp!(t_4, Arguments);
            let mut t_9 = rt::room!([*const Type; 2]);
            rt::temp!(t_8, vector_const_Type_ptr);
            rt::ok!(Self::GenerateCall(
                &raw mut converted_length,
                this,
                {
                    string::ctor_0(t_3.p(), c"Convert".as_ptr(), rt::zeroed!(allocator_i8));
                    t_3.live()
                },
                {
                    {
                        let v_5 = t_4.p();
                        VisitResultVector::ctor_initializer_list_VisitResult(
                            &raw mut (*v_5).parameters,
                            initializer_list_VisitResult {
                                __begin_: {
                                    let a_7 = t_6.p() as *mut VisitResult;
                                    VisitResult::torque_ctor_VisitResult_ref_dcf38(a_7, &raw const length);
                                    t_6.live()
                                } as *const VisitResult,
                                __size_: 1,
                            },
                        );
                        (*v_5).labels = vector_Binding_LocalLabel_ptr::new();
                    }
                    t_4.live()
                },
                {
                    vector_const_Type_ptr::ctor_initializer_list_const_Type_ptr(
                        t_8.p(),
                        initializer_list_const_Type_ptr {
                            __begin_: {
                                t_9 = [rt::ok!(TypeOracle::GetIntPtrType()), VisitResult::type_(&raw const length)];
                                &raw const t_9
                            } as *const *const Type,
                            __size_: 2,
                        },
                    );
                    t_8.live()
                },
                false
            ));
        }
        let _converted_length = rt::guard(&raw mut converted_length);
        {
            rt::temp!(t_10, VisitResult);
            rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut stack_scope, {
                VisitResult::torque_ctor_VisitResult_ref_dcf38(t_10.p(), &raw const converted_length);
                t_10.live()
            }));
        }
    }

    pub unsafe fn GenerateArrayLength(
        ret: *mut VisitResult,
        this: *mut Self,
        object: *mut VisitResult,
        field: *const Field,
    ) {
        let mut stack_scope = ImplementationVisitor_StackScope::new(this);
        let _stack_scope = rt::guard(&raw mut stack_scope);
        let class_type =
            *optional_const_ClassType_ptr::__Cr_op_deref_406f0(&mut Type::ClassSupertype(VisitResult::type_(object)));
        let mut bindings = rt::room!(map_string_LocalValue);
        map_string_LocalValue::ctor(&raw mut bindings);
        let _bindings = rt::guard(&raw mut bindings);
        let mut before_current: bool = true;
        {
            let mut range_1 = rt::room!(vector_Field);
            rt::ok!(ClassType::ComputeAllFields(&raw mut range_1, class_type));
            let ___range2 = rt::guard(&raw mut range_1);
            for f in rt::each(vector_Field::begin(&raw mut range_1).__i_, vector_Field::end(&raw mut range_1).__i_) {
                if op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                    &raw const (*field).name_and_type.name,
                    &raw const (*f).name_and_type.name,
                ) {
                    before_current = false;
                }
                // We can't generate field references eagerly here, because some preceding
                // fields might be optional, and attempting to get a reference to an
                // optional field can crash the program if the field isn't present.
                // Instead, we use the lazy form of LocalValue to only generate field
                // references if they are used in the length expression.
                {
                    rt::temp!(t_4, ImplementationVisitor_GenerateArrayLength_Lambda);
                    rt::large_temp!(t_3, __Cr_function_fn_c4f1c);
                    rt::temp!(t_6, string);
                    rt::temp!(t_7, string);
                    rt::large_temp!(t_2, LocalValue);
                    rt::large_temp!(t_1, pair_const_string_LocalValue);
                    map_string_LocalValue::insert(&raw mut bindings, {
                        pair_const_string_LocalValue::ctor_string_ref_LocalValue_0(
                            t_1.p(),
                            &raw const (*f).name_and_type.name,
                            {
                                if (*f).const_qualified {
                                    if before_current {
                                        LocalValue::ctor_function_fn(t_2.p(), {
                                            __Cr_function_fn_c4f1c::ctor_Lambda_void(t_3.p(), {
                                                {
                                                    let v_5 = t_4.p();
                                                    (*v_5).this_ = this;
                                                    VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                                        &raw mut (*v_5).object,
                                                        object,
                                                    );
                                                    Field::torque_ctor_Field_ref_d44ae(&raw mut (*v_5).f, f);
                                                    (*v_5).class_type = class_type;
                                                }
                                                t_4.live()
                                            });
                                            t_3.live()
                                        });
                                    } else {
                                        LocalValue::ctor(t_2.p(), {
                                            string::ctor_0(
                                                t_6.p(),
                                                c"Array lengths may only refer to fields defined earlier".as_ptr(),
                                                rt::zeroed!(allocator_i8),
                                            );
                                            t_6.live()
                                        });
                                    }
                                } else {
                                    LocalValue::ctor(t_2.p(), {
                                        string::ctor_0(
                                            t_7.p(),
                                            c"Non-const fields cannot be used for array lengths.".as_ptr(),
                                            rt::zeroed!(allocator_i8),
                                        );
                                        t_7.live()
                                    });
                                }
                                t_2.live()
                            },
                        );
                        t_1.live()
                    })
                };
            }
        }
        {
            rt::temp!(t_8, VisitResult);
            rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut stack_scope, {
                rt::ok!(Self::GenerateArrayLength_Expression_ptr(
                    t_8.p(),
                    this,
                    (*optional_ClassFieldIndexInfo::op_arrow_const(&raw const (*field).index)).expr,
                    AggregateType::nspace(class_type as *const AggregateType),
                    &raw const bindings
                ));
                t_8.live()
            }));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplementationVisitor_GenerateArrayLength_Lambda {
    pub this_: *mut ImplementationVisitor,
    pub object: VisitResult,
    pub f: Field,
    pub class_type: *const ClassType,
}

impl rt::Destroy for ImplementationVisitor_GenerateArrayLength_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImplementationVisitor_GenerateArrayLength_Lambda) {
        ImplementationVisitor_GenerateArrayLength_Lambda::dtor(this)
    }
}

pub static Lambda_TYPE_INFO_28103: rt::Const<rt::TypeInfo> = rt::Const::new(rt::TypeInfo::new(
    c"ZN2v88internal6torque21ImplementationVisitor19GenerateArrayLengthENS1_11VisitResultERKNS1_5FieldEE3$_0",
));

impl ImplementationVisitor_GenerateArrayLength_Lambda {
    #[inline]
    pub unsafe fn torque_ctor_Lambda_ref_d8f7d(this: *mut Self, p1: *const Self) {
        (*this).this_ = (*p1).this_;
        VisitResult::torque_ctor_VisitResult_ref_dcf38(&raw mut (*this).object, &raw const (*p1).object);
        Field::torque_ctor_Field_ref_d44ae(&raw mut (*this).f, &raw const (*p1).f);
        (*this).class_type = (*p1).class_type;
    }

    #[inline]
    pub unsafe fn torque_ctor_Lambda_ref_a469e(this: *mut Self, p1: *mut Self) {
        (*this).this_ = (*p1).this_;
        VisitResult::torque_ctor_VisitResult_ref_8bba7(&raw mut (*this).object, &raw mut (*p1).object);
        Field::torque_ctor_Field_ref_d44ae(&raw mut (*this).f, &raw const (*p1).f);
        (*this).class_type = (*p1).class_type;
    }

    #[inline]
    pub unsafe fn call(ret: *mut LocationReference, this: *const Self) {
        {
            rt::temp!(t_1, VisitResult);
            rt::ok!(ImplementationVisitor::GenerateFieldReference(
                ret,
                (*this).this_,
                {
                    VisitResult::torque_ctor_VisitResult_ref_dcf38(t_1.p(), &raw const (*this).object);
                    t_1.live()
                },
                &raw const (*this).f,
                (*this).class_type,
                false
            ));
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Field::dtor(&raw mut (*this).f);
        VisitResult::dtor(&raw mut (*this).object);
    }
}

impl ImplementationVisitor {
    pub unsafe fn GenerateArrayLength_ClassType_ptr(
        ret: *mut VisitResult,
        this: *mut Self,
        class_type: *const ClassType,
        initializer_results: *const InitializerResults,
        field: *const Field,
    ) {
        let mut stack_scope = ImplementationVisitor_StackScope::new(this);
        let _stack_scope = rt::guard(&raw mut stack_scope);
        let mut bindings = rt::room!(map_string_LocalValue);
        map_string_LocalValue::ctor(&raw mut bindings);
        let _bindings = rt::guard(&raw mut bindings);
        {
            let mut range_1 = rt::room!(vector_Field);
            rt::ok!(ClassType::ComputeAllFields(&raw mut range_1, class_type));
            let ___range2 = rt::guard(&raw mut range_1);
            for f in rt::each(vector_Field::begin(&raw mut range_1).__i_, vector_Field::end(&raw mut range_1).__i_) {
                if optional_ClassFieldIndexInfo::to_bool(&raw const (*f).index) {
                    break;
                }
                let fieldname: *const string = &raw const (*f).name_and_type.name;
                let mut value = rt::room!(VisitResult);
                VisitResult::torque_ctor_VisitResult_ref_dcf38(
                    &raw mut value,
                    map_string_VisitResult::at(&raw const (*initializer_results).field_value_map, fieldname),
                );
                let _value = rt::guard(&raw mut value);
                {
                    rt::temp!(t_4, VisitResult);
                    rt::temp!(t_5, string);
                    rt::large_temp!(t_3, LocationReference);
                    rt::temp!(t_6, string);
                    rt::large_temp!(t_2, LocalValue);
                    rt::large_temp!(t_1, pair_const_string_LocalValue);
                    map_string_LocalValue::insert(&raw mut bindings, {
                        pair_const_string_LocalValue::ctor_string_ref_LocalValue_0(t_1.p(), fieldname, {
                            if (*f).const_qualified {
                                LocalValue::ctor_LocationReference(t_2.p(), {
                                    LocationReference::Temporary(
                                        t_3.p(),
                                        {
                                            VisitResult::torque_ctor_VisitResult_ref_dcf38(t_4.p(), &raw const value);
                                            t_4.live()
                                        },
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8(
                                                t_5.p(),
                                                c"initial field ".as_ptr(),
                                                fieldname,
                                            );
                                            t_5.live()
                                        },
                                    );
                                    t_3.live()
                                });
                            } else {
                                LocalValue::ctor(t_2.p(), {
                                    string::ctor_0(
                                        t_6.p(),
                                        c"Non-const fields cannot be used for array lengths.".as_ptr(),
                                        rt::zeroed!(allocator_i8),
                                    );
                                    t_6.live()
                                });
                            }
                            t_2.live()
                        });
                        t_1.live()
                    })
                };
            }
        }
        {
            rt::temp!(t_7, VisitResult);
            rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut stack_scope, {
                rt::ok!(Self::GenerateArrayLength_Expression_ptr(
                    t_7.p(),
                    this,
                    (*optional_ClassFieldIndexInfo::op_arrow_const(&raw const (*field).index)).expr,
                    AggregateType::nspace(class_type as *const AggregateType),
                    &raw const bindings
                ));
                t_7.live()
            }));
        }
    }

    pub unsafe fn GenerateLayoutForInitialization(
        ret: *mut LayoutForInitialization,
        this: *mut Self,
        class_type: *const ClassType,
        initializer_results: *const InitializerResults,
    ) {
        LayoutForInitialization::ctor(ret);
        let _layout = rt::guard(ret);
        let mut offset = VisitResult::new();
        let _offset = rt::guard(&raw mut offset);
        {
            let mut range_1 = rt::room!(vector_Field);
            rt::ok!(ClassType::ComputeAllFields(&raw mut range_1, class_type));
            let ___range2 = rt::guard(&raw mut range_1);
            let mut begin_1 = vector_Field::begin(&raw mut range_1);
            let end_1 = vector_Field::end(&raw mut range_1);
            while !op_eq___wrap_iter_Field_ptr_ref(begin_1, end_1) {
                {
                    let mut f = rt::room!(Field);
                    Field::torque_ctor_Field_ref_d44ae(&raw mut f, begin_1.op_deref());
                    let _f = rt::guard(&raw mut f);
                    if f.offset.base.base.base.base.base.__Cr_has_value_const_ae4cb() {
                        {
                            rt::temp!(t_2, string);
                            rt::temp!(t_1, VisitResult);
                            VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut offset, {
                                VisitResult::ctor_Type_ptr_string_ref(
                                    t_1.p(),
                                    rt::ok!(TypeOracle::GetConstInt31Type()),
                                    {
                                        torque_ToString_usize_ref_usize_ref_40_9bf59(
                                            t_2.p(),
                                            optional_usize::__Cr_op_deref_9e926(&raw mut f.offset),
                                        );
                                        t_2.live()
                                    },
                                );
                                t_1.live()
                            })
                        };
                    }
                    VisitResult::torque_op_assign_VisitResult_ref_f17c7(
                        map_string_VisitResult::op_index(&raw mut (*ret).offsets, &raw const f.name_and_type.name),
                        &raw const offset,
                    );
                    if optional_ClassFieldIndexInfo::to_bool(&raw const f.index) {
                        let mut element_size: usize = 0;
                        let mut element_size_string = rt::room!(string);
                        string::ctor(&raw mut element_size_string);
                        let _element_size_string = rt::guard(&raw mut element_size_string);
                        {
                            rt::temp!(t_3, optional_tuple_usize_string);
                            let a_4 = optional_tuple_usize_string::__Cr_op_deref_273c6({
                                rt::ok!(SizeOf(t_3.p(), f.name_and_type.type_));
                                t_3.live()
                            });
                            tuple_usize_ref_string_ref::op_assign_usize_string_0(
                                &mut tie_usize_string(&raw mut element_size, &raw mut element_size_string),
                                a_4,
                            )
                        };
                        let mut array_element_size = rt::room!(VisitResult);
                        rt::ok!(CppConstant(
                            &raw mut array_element_size,
                            rt::ok!(TypeOracle::GetConstInt31Type()),
                            &raw const element_size_string
                        ));
                        let _array_element_size = rt::guard(&raw mut array_element_size);
                        let mut array_length = rt::room!(VisitResult);
                        rt::ok!(Self::GenerateArrayLength_ClassType_ptr(
                            &raw mut array_length,
                            this,
                            class_type,
                            initializer_results,
                            &raw const f
                        ));
                        let _array_length = rt::guard(&raw mut array_length);
                        VisitResult::torque_op_assign_VisitResult_ref_f17c7(
                            map_string_VisitResult::op_index(
                                &raw mut (*ret).array_lengths,
                                &raw const f.name_and_type.name,
                            ),
                            &raw const array_length,
                        );
                        let mut arguments = Arguments::new();
                        let _arguments = rt::guard(&raw mut arguments);
                        {
                            rt::large_temp!(t_6, [VisitResult; 3]);
                            rt::temp!(t_5, VisitResultVector);
                            VisitResultVector::op_assign(&raw mut arguments.parameters, {
                                VisitResultVector::ctor_initializer_list_VisitResult(
                                    t_5.p(),
                                    initializer_list_VisitResult {
                                        __begin_: {
                                            {
                                                let a_7 = t_6.p() as *mut VisitResult;
                                                VisitResult::torque_ctor_VisitResult_ref_dcf38(a_7, &raw const offset);
                                                VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                                    a_7.add(1),
                                                    &raw const array_length,
                                                );
                                                VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                                    a_7.add(2),
                                                    &raw const array_element_size,
                                                );
                                            }
                                            t_6.live()
                                        } as *const VisitResult,
                                        __size_: 3,
                                    },
                                );
                                t_5.live()
                            })
                        };
                        {
                            rt::temp!(t_11, [string; 1]);
                            rt::temp!(t_10, vector_string);
                            rt::temp!(t_13, string);
                            rt::temp!(t_9, QualifiedName);
                            rt::temp!(t_14, Arguments);
                            rt::temp!(t_15, vector_const_Type_ptr);
                            rt::temp!(t_8, VisitResult);
                            VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut offset, {
                                rt::ok!(Self::GenerateCall_QualifiedName_ref(
                                    t_8.p(),
                                    this,
                                    {
                                        QualifiedName::ctor_vector_string(
                                            t_9.p(),
                                            {
                                                vector_string::__Cr_ctor_initializer_list_string_bb016(
                                                    t_10.p(),
                                                    initializer_list_string {
                                                        __begin_: {
                                                            let a_12 = t_11.p() as *mut string;
                                                            string::ctor_0(
                                                                a_12,
                                                                *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                                rt::zeroed!(allocator_i8),
                                                            );
                                                            t_11.live()
                                                        }
                                                            as *const string,
                                                        __size_: 1,
                                                    },
                                                );
                                                t_10.live()
                                            },
                                            {
                                                string::ctor_0(
                                                    t_13.p(),
                                                    c"AddIndexedFieldSizeToObjectSize".as_ptr(),
                                                    rt::zeroed!(allocator_i8),
                                                );
                                                t_13.live()
                                            },
                                        );
                                        t_9.live()
                                    },
                                    {
                                        Arguments::ctor(t_14.p(), &raw const arguments);
                                        t_14.live()
                                    },
                                    {
                                        *t_15.p() = vector_const_Type_ptr::new();
                                        t_15.live()
                                    },
                                    false
                                ));
                                t_8.live()
                            })
                        };
                    }
                }
                __wrap_iter_Field_ptr::op_inc(&raw mut begin_1);
            }
        }
        if ResidueClass::SingleValue(&rt::ok!(ClassType::size(class_type))).__Cr_to_bool_const_6818e() {
            {
                let mut t_18 = rt::room!(ResidueClass);
                let mut t_19 = rt::room!(optional_usize);
                rt::temp!(t_17, string);
                rt::temp!(t_16, VisitResult);
                VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut (*ret).size, {
                    VisitResult::ctor_Type_ptr_string_ref(t_16.p(), rt::ok!(TypeOracle::GetConstInt31Type()), {
                        ToString_usize(
                            t_17.p(),
                            optional_usize::__Cr_op_deref_7f3d7({
                                t_19 = ResidueClass::SingleValue({
                                    t_18 = rt::ok!(ClassType::size(class_type));
                                    &raw const t_18
                                });
                                &raw mut t_19
                            }),
                        );
                        t_17.live()
                    });
                    t_16.live()
                })
            };
        } else {
            VisitResult::torque_op_assign_VisitResult_ref_f17c7(&raw mut (*ret).size, &raw const offset);
        }
        if 1usize.wrapping_shl(ResidueClass::AlignmentLog2(&rt::ok!(ClassType::size(class_type))) as u32)
            < TargetArchitecture::TaggedSize()
        {
            let mut arguments = Arguments::new();
            let _arguments_2 = rt::guard(&raw mut arguments);
            {
                rt::temp!(t_21, [VisitResult; 1]);
                rt::temp!(t_20, VisitResultVector);
                VisitResultVector::op_assign(&raw mut arguments.parameters, {
                    VisitResultVector::ctor_initializer_list_VisitResult(
                        t_20.p(),
                        initializer_list_VisitResult {
                            __begin_: {
                                let a_22 = t_21.p() as *mut VisitResult;
                                VisitResult::torque_ctor_VisitResult_ref_dcf38(a_22, &raw const (*ret).size);
                                t_21.live()
                            } as *const VisitResult,
                            __size_: 1,
                        },
                    );
                    t_20.live()
                })
            };
            {
                rt::temp!(t_26, [string; 1]);
                rt::temp!(t_25, vector_string);
                rt::temp!(t_28, string);
                rt::temp!(t_24, QualifiedName);
                rt::temp!(t_29, Arguments);
                rt::temp!(t_30, vector_const_Type_ptr);
                rt::temp!(t_23, VisitResult);
                VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut (*ret).size, {
                    rt::ok!(Self::GenerateCall_QualifiedName_ref(
                        t_23.p(),
                        this,
                        {
                            QualifiedName::ctor_vector_string(
                                t_24.p(),
                                {
                                    vector_string::__Cr_ctor_initializer_list_string_bb016(
                                        t_25.p(),
                                        initializer_list_string {
                                            __begin_: {
                                                let a_27 = t_26.p() as *mut string;
                                                string::ctor_0(
                                                    a_27,
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator_i8),
                                                );
                                                t_26.live()
                                            } as *const string,
                                            __size_: 1,
                                        },
                                    );
                                    t_25.live()
                                },
                                {
                                    string::ctor_0(t_28.p(), c"AlignTagged".as_ptr(), rt::zeroed!(allocator_i8));
                                    t_28.live()
                                },
                            );
                            t_24.live()
                        },
                        {
                            Arguments::ctor(t_29.p(), &raw const arguments);
                            t_29.live()
                        },
                        {
                            *t_30.p() = vector_const_Type_ptr::new();
                            t_30.live()
                        },
                        false
                    ));
                    t_23.live()
                })
            };
        }
        _layout.forget();
    }

    pub unsafe fn Visit_NewExpression_ptr(ret: *mut VisitResult, this: *mut Self, expr: *mut NewExpression) {
        let mut stack_scope = ImplementationVisitor_StackScope::new(this);
        let _stack_scope = rt::guard(&raw mut stack_scope);
        let type_ = rt::ok!(TypeVisitor::ComputeType((*expr).type_));
        let class_type = ClassType::torque_DynamicCast_TypeBase_ptr_1698a(type_ as *const TypeBase);
        if class_type.is_null() {
            {
                ReportError_i8_array_ref_f581(
                    c"type for new expression must be a class, \"".as_ptr() as *const [i8; 43],
                    type_,
                    c"\" is not".as_ptr() as *const [i8; 9],
                );
                return rt::nothing();
            };
        }
        if !ClassType::AllowInstantiation(class_type) {
            // Classes that are only used for testing should never be instantiated.
            {
                ReportError_ClassType_ref_i8_array_ref(
                    class_type,
                    c" cannot be allocated with new (it's used for testing)".as_ptr() as *const [i8; 54],
                );
                return rt::nothing();
            };
        }
        let mut initializer_results = rt::room!(InitializerResults);
        rt::ok!(Self::VisitInitializerResults(
            &raw mut initializer_results,
            this,
            class_type,
            &raw const (*expr).initializers
        ));
        let _initializer_results = rt::guard(&raw mut initializer_results);
        let map_field: *const Field = {
            rt::temp!(t_1, string);
            rt::ok!(AggregateType::LookupField(class_type as *const AggregateType, {
                string::ctor_0(t_1.p(), c"map".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            }))
        };
        if *optional_usize::__Cr_op_deref_const_9e2d4(&raw const (*map_field).offset) != 0 {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_6771a(
                    c"class initializers must have a map as first parameter".as_ptr() as *const [i8; 54],
                );
                return rt::nothing();
            };
        }
        let initializer_fields: *const map_string_VisitResult = &raw const initializer_results.field_value_map;
        let it_object_map =
            map_string_VisitResult::find(initializer_fields, &raw const (*map_field).name_and_type.name);
        let mut object_map = VisitResult::new();
        let _object_map = rt::guard(&raw mut object_map);
        if ClassType::IsExtern(class_type) {
            if op_eq___map_const_iterator_40ab_ref(it_object_map, map_string_VisitResult::end(initializer_fields)) {
                {
                    ReportError_i8_array_ref_1bf5(
                        c"Constructor for ".as_ptr() as *const [i8; 17],
                        AggregateType::name(class_type as *const AggregateType),
                        c" needs Map argument!".as_ptr() as *const [i8; 21],
                    );
                    return rt::nothing();
                };
            }
            VisitResult::torque_op_assign_VisitResult_ref_f17c7(
                &raw mut object_map,
                &raw const (*__map_const_iterator_40ab::op_arrow(&raw const it_object_map)).second,
            );
        } else {
            if op_ne___map_const_iterator_40ab_ref(it_object_map, map_string_VisitResult::end(initializer_fields)) {
                {
                    ReportError_i8_array_ref_dd97(
                        c"Constructor for ".as_ptr() as *const [i8; 17],
                        AggregateType::name(class_type as *const AggregateType),
                        c" must not specify Map argument; it is automatically inserted.".as_ptr() as *const [i8; 62],
                    );
                    return rt::nothing();
                };
            }
            let mut get_struct_map_arguments = Arguments::new();
            let _get_struct_map_arguments = rt::guard(&raw mut get_struct_map_arguments);
            {
                rt::temp!(t_4, string);
                rt::temp!(t_3, string);
                rt::temp!(t_2, VisitResult);
                vector_VisitResult::__Cr_push_back_VisitResult_ref_49d48(
                    &raw mut get_struct_map_arguments.parameters.base,
                    {
                        rt::ok!(CppConstant(t_2.p(), rt::ok!(TypeOracle::GetConstexprInstanceTypeType()), {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    CapifyStringWithUnderscores(
                                        t_4.p(),
                                        AggregateType::name(class_type as *const AggregateType),
                                    );
                                    t_4.live()
                                },
                                c"_TYPE".as_ptr(),
                            );
                            t_3.live()
                        }));
                        t_2.live()
                    },
                );
            }
            {
                rt::temp!(t_8, [string; 1]);
                rt::temp!(t_7, vector_string);
                rt::temp!(t_10, string);
                rt::temp!(t_6, QualifiedName);
                rt::temp!(t_11, Arguments);
                rt::temp!(t_12, vector_const_Type_ptr);
                rt::temp!(t_5, VisitResult);
                VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut object_map, {
                    rt::ok!(Self::GenerateCall_QualifiedName_ref(
                        t_5.p(),
                        this,
                        {
                            QualifiedName::ctor_vector_string(
                                t_6.p(),
                                {
                                    vector_string::__Cr_ctor_initializer_list_string_bb016(
                                        t_7.p(),
                                        initializer_list_string {
                                            __begin_: {
                                                let a_9 = t_8.p() as *mut string;
                                                string::ctor_0(
                                                    a_9,
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator_i8),
                                                );
                                                t_8.live()
                                            } as *const string,
                                            __size_: 1,
                                        },
                                    );
                                    t_7.live()
                                },
                                {
                                    string::ctor_0(t_10.p(), c"GetInstanceTypeMap".as_ptr(), rt::zeroed!(allocator_i8));
                                    t_10.live()
                                },
                            );
                            t_6.live()
                        },
                        {
                            Arguments::ctor(t_11.p(), &raw const get_struct_map_arguments);
                            t_11.live()
                        },
                        {
                            *t_12.p() = vector_const_Type_ptr::new();
                            t_12.live()
                        },
                        false
                    ));
                    t_5.live()
                })
            };
            let mut current_pos = rt::room!(ContextualVariable_e4cb_Scope);
            ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(
                &raw mut current_pos,
                &raw mut (*expr).base.base.pos,
            );
            let _current_pos = rt::guard(&raw mut current_pos);
            vector_Identifier_ptr::insert(
                &raw mut initializer_results.names,
                __wrap_iter_const_Identifier_ptr_ptr::new_Identifier_ptr_ptr_0(vector_Identifier_ptr::begin(
                    &raw mut initializer_results.names,
                )),
                &mut MakeNode_Identifier_const_i8_ptr(c"map".as_ptr()),
            );
            VisitResult::torque_op_assign_VisitResult_ref_f17c7(
                map_string_VisitResult::op_index(
                    &raw mut initializer_results.field_value_map,
                    &raw const (*map_field).name_and_type.name,
                ),
                &raw const object_map,
            );
        }
        {
            rt::temp!(t_13, vector_Field);
            rt::ok!(Self::CheckInitializersWellformed_Field(
                this,
                AggregateType::name(class_type as *const AggregateType),
                {
                    rt::ok!(ClassType::ComputeAllFields(t_13.p(), class_type));
                    t_13.live()
                },
                &raw const (*expr).initializers,
                !ClassType::IsExtern(class_type)
            ));
        }
        let mut layout = rt::room!(LayoutForInitialization);
        rt::ok!(Self::GenerateLayoutForInitialization(
            &raw mut layout,
            this,
            class_type,
            &raw const initializer_results
        ));
        let _layout = rt::guard(&raw mut layout);
        let mut allocate_arguments = Arguments::new();
        let _allocate_arguments = rt::guard(&raw mut allocate_arguments);
        vector_VisitResult::__Cr_push_back_VisitResult_ref_b85de(
            &raw mut allocate_arguments.parameters.base,
            &raw const layout.size,
        );
        vector_VisitResult::__Cr_push_back_VisitResult_ref_b85de(
            &raw mut allocate_arguments.parameters.base,
            &raw const object_map,
        );
        {
            rt::temp!(t_14, VisitResult);
            vector_VisitResult::__Cr_push_back_VisitResult_ref_49d48(&raw mut allocate_arguments.parameters.base, {
                rt::ok!(Self::GenerateBoolConstant(t_14.p(), this, (*expr).clear_padding));
                t_14.live()
            });
        }
        let mut allocate_result = rt::room!(VisitResult);
        {
            rt::temp!(t_17, [string; 1]);
            rt::temp!(t_16, vector_string);
            rt::temp!(t_19, string);
            rt::temp!(t_15, QualifiedName);
            rt::temp!(t_20, Arguments);
            let mut t_22 = rt::room!([*const Type; 1]);
            rt::temp!(t_21, vector_const_Type_ptr);
            rt::ok!(Self::GenerateCall_QualifiedName_ref(
                &raw mut allocate_result,
                this,
                {
                    QualifiedName::ctor_vector_string(
                        t_15.p(),
                        {
                            vector_string::__Cr_ctor_initializer_list_string_bb016(
                                t_16.p(),
                                initializer_list_string {
                                    __begin_: {
                                        let a_18 = t_17.p() as *mut string;
                                        string::ctor_0(
                                            a_18,
                                            *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                            rt::zeroed!(allocator_i8),
                                        );
                                        t_17.live()
                                    } as *const string,
                                    __size_: 1,
                                },
                            );
                            t_16.live()
                        },
                        {
                            string::ctor_0(t_19.p(), c"AllocateFromNew".as_ptr(), rt::zeroed!(allocator_i8));
                            t_19.live()
                        },
                    );
                    t_15.live()
                },
                {
                    Arguments::ctor(t_20.p(), &raw const allocate_arguments);
                    t_20.live()
                },
                {
                    vector_const_Type_ptr::ctor_initializer_list_const_Type_ptr(
                        t_21.p(),
                        initializer_list_const_Type_ptr {
                            __begin_: {
                                t_22 = [class_type as *const Type];
                                &raw const t_22
                            } as *const *const Type,
                            __size_: 1,
                        },
                    );
                    t_21.live()
                },
                false
            ));
        }
        let _allocate_result = rt::guard(&raw mut allocate_result);
        {
            rt::temp!(t_23, VisitResult);
            rt::ok!(Self::InitializeClass(
                this,
                class_type,
                {
                    VisitResult::torque_ctor_VisitResult_ref_dcf38(t_23.p(), &raw const allocate_result);
                    t_23.live()
                },
                &raw const initializer_results,
                &raw const layout
            ));
        }
        {
            rt::temp!(t_25, string);
            rt::temp!(t_28, [VisitResult; 1]);
            rt::temp!(t_26, Arguments);
            let mut t_31 = rt::room!([*const Type; 1]);
            rt::temp!(t_30, vector_const_Type_ptr);
            rt::temp!(t_24, VisitResult);
            rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut stack_scope, {
                rt::ok!(Self::GenerateCall(
                    t_24.p(),
                    this,
                    {
                        string::ctor_0(t_25.p(), c"%RawDownCast".as_ptr(), rt::zeroed!(allocator_i8));
                        t_25.live()
                    },
                    {
                        {
                            let v_27 = t_26.p();
                            VisitResultVector::ctor_initializer_list_VisitResult(
                                &raw mut (*v_27).parameters,
                                initializer_list_VisitResult {
                                    __begin_: {
                                        let a_29 = t_28.p() as *mut VisitResult;
                                        VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                            a_29,
                                            &raw const allocate_result,
                                        );
                                        t_28.live()
                                    } as *const VisitResult,
                                    __size_: 1,
                                },
                            );
                            (*v_27).labels = vector_Binding_LocalLabel_ptr::new();
                        }
                        t_26.live()
                    },
                    {
                        vector_const_Type_ptr::ctor_initializer_list_const_Type_ptr(
                            t_30.p(),
                            initializer_list_const_Type_ptr {
                                __begin_: {
                                    t_31 = [class_type as *const Type];
                                    &raw const t_31
                                } as *const *const Type,
                                __size_: 1,
                            },
                        );
                        t_30.live()
                    },
                    false
                ));
                t_24.live()
            }));
        }
    }

    pub unsafe fn Visit_BreakStatement_ptr(this: *mut Self, stmt: *mut BreakStatement) -> *const Type {
        let mut break_label: optional_Binding_LocalLabel_ptr = {
            rt::temp!(t_1, string);
            rt::ok!(Self::TryLookupLabel(this, {
                string::ctor_0(t_1.p(), *kBreakLabelName.p(), rt::zeroed!(allocator_i8));
                t_1.live()
            }))
        };
        if !break_label.to_bool() {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_c1b5f(
                    c"break used outside of loop".as_ptr() as *const [i8; 27]
                );
                return rt::nothing();
            };
        }
        rt::ok!(CfgAssembler::Goto(
            Self::assembler(this),
            (**optional_Binding_LocalLabel_ptr::op_deref(&raw mut break_label)).base.block
        ));
        rt::ok!(TypeOracle::GetNeverType())
    }

    pub unsafe fn Visit_ContinueStatement_ptr(this: *mut Self, stmt: *mut ContinueStatement) -> *const Type {
        let mut continue_label: optional_Binding_LocalLabel_ptr = {
            rt::temp!(t_1, string);
            rt::ok!(Self::TryLookupLabel(this, {
                string::ctor_0(t_1.p(), *kContinueLabelName.p(), rt::zeroed!(allocator_i8));
                t_1.live()
            }))
        };
        if !continue_label.to_bool() {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_bfce3(
                    c"continue used outside of loop".as_ptr() as *const [i8; 30]
                );
                return rt::nothing();
            };
        }
        rt::ok!(CfgAssembler::Goto(
            Self::assembler(this),
            (**optional_Binding_LocalLabel_ptr::op_deref(&raw mut continue_label)).base.block
        ));
        rt::ok!(TypeOracle::GetNeverType())
    }

    pub unsafe fn Visit_ForLoopStatement_ptr(this: *mut Self, stmt: *mut ForLoopStatement) -> *const Type {
        let mut loop_bindings = BlockBindings_LocalValue::new(ContextualVariable_6d75::Get());
        let _loop_bindings = rt::guard(&raw mut loop_bindings);
        if (*stmt).var_declaration.to_bool() {
            rt::ok!(Self::Visit_VarDeclarationStatement_ptr_BlockBindings_Local(
                this,
                *optional_VarDeclarationStatement_ptr::op_deref(&raw mut (*stmt).var_declaration),
                &raw mut loop_bindings
            ));
        }
        let body_block: *mut Block = {
            rt::temp!(t_1, optional_Stack_const_Type_ptr);
            CfgAssembler::NewBlock(
                Self::assembler(this),
                {
                    optional_Stack_const_Type_ptr::__Cr_ctor_Stack_const_Type_ptr_ref_0_Stack_const_Type_ptr_ref_389_47031(t_1.p(), CfgAssembler::CurrentStack(Self::assembler(this)));
                    t_1.live()
                },
                false,
            )
        };
        let exit_block: *mut Block = {
            rt::temp!(t_2, optional_Stack_const_Type_ptr);
            CfgAssembler::NewBlock(
                Self::assembler(this),
                {
                    optional_Stack_const_Type_ptr::__Cr_ctor_Stack_const_Type_ptr_ref_0_Stack_const_Type_ptr_ref_389_47031(t_2.p(), CfgAssembler::CurrentStack(Self::assembler(this)));
                    t_2.live()
                },
                false,
            )
        };
        let header_block = CfgAssembler::NewBlock(
            Self::assembler(this),
            &mut rt::scoped(optional_Stack_const_Type_ptr::new(nullopt)).0,
            false,
        );
        rt::ok!(CfgAssembler::Goto(Self::assembler(this), header_block));
        CfgAssembler::Bind(Self::assembler(this), header_block);
        // The continue label is where "continue" statements jump to. If no action
        // expression is provided, we jump directly to the header.
        let mut continue_block = header_block;
        // The action label is only needed when an action expression was provided.
        let mut action_block: *mut Block = std::ptr::null_mut::<Block>();
        if (*stmt).action.to_bool() {
            action_block = CfgAssembler::NewBlock(
                Self::assembler(this),
                &mut rt::scoped(optional_Stack_const_Type_ptr::new(nullopt)).0,
                false,
            );
            // The action expression needs to be executed on a continue.
            continue_block = action_block;
        }
        if (*stmt).test.to_bool() {
            rt::ok!(Self::GenerateExpressionBranch(
                this,
                *optional_Expression_ptr::op_deref(&raw mut (*stmt).test),
                body_block,
                exit_block
            ));
        } else {
            rt::ok!(CfgAssembler::Goto(Self::assembler(this), body_block));
        }
        CfgAssembler::Bind(Self::assembler(this), body_block);
        {
            rt::large!(activator, ImplementationVisitor_BreakContinueActivator);
            ImplementationVisitor_BreakContinueActivator::ctor(activator, exit_block, continue_block);
            let _activator = rt::guard(activator);
            let body_result = rt::ok!(Self::Visit_Statement_ptr(this, (*stmt).body));
            if body_result != rt::ok!(TypeOracle::GetNeverType()) {
                rt::ok!(CfgAssembler::Goto(Self::assembler(this), continue_block));
            }
        }
        if (*stmt).action.to_bool() {
            CfgAssembler::Bind(Self::assembler(this), action_block);
            let action_result = rt::ok!(Self::Visit_Statement_ptr(
                this,
                *optional_Statement_ptr::__Cr_op_deref_e0d32(&raw mut (*stmt).action)
            ));
            if action_result != rt::ok!(TypeOracle::GetNeverType()) {
                rt::ok!(CfgAssembler::Goto(Self::assembler(this), header_block));
            }
        }
        CfgAssembler::Bind(Self::assembler(this), exit_block);
        rt::ok!(TypeOracle::GetVoidType())
    }

    pub unsafe fn Visit_SpreadExpression_ptr(ret: *mut VisitResult, this: *mut Self, expr: *mut SpreadExpression) {
        {
            torque_ReportError_i8_array_ref_i8_array_ref_95_a3216(
                c"spread operators are only currently supported in indexed class field initialization expressions"
                    .as_ptr() as *const [i8; 96],
            );
            return rt::nothing();
        }
    }

    pub unsafe fn GenerateRust(this: *mut Self, dir: *const string) {
        {
            let mut range_1 = rt::room!(vector_SourceId);
            SourceFileMap::AllSources(&raw mut range_1);
            let ___range2 = rt::guard(&raw mut range_1);
            for file in
                rt::values(vector_SourceId::begin(&raw mut range_1).__i_, vector_SourceId::end(&raw mut range_1).__i_)
            {
                let mut code = rt::room!(string);
                stringstream::str__const(&raw mut code, &raw const (*GlobalContext::GeneratedPerFile(file)).rust_file);
                let _code = rt::guard(&raw mut code);
                if !string::empty(&raw const code) {
                    rt::ok!(RustBorder::AddFile(file, &raw const code));
                }
            }
        }
        {
            let mut range_2 = rt::room!(map_string_string);
            rt::ok!(RustBorder::Files(&raw mut range_2));
            let ___range2_2 = rt::guard(&raw mut range_2);
            let mut begin_2 = map_string_string::__Cr_begin_9e3db(&raw mut range_2);
            let end_2 = map_string_string::__Cr_end_16cc6(&raw mut range_2);
            while op_ne___map_iterator_5ad6_ref(begin_2, end_2) {
                let parts: *const pair_const_string_string =
                    __map_iterator_5ad6::__Cr_op_deref_const_e2603(&raw const begin_2);
                let name: *const string = get_0_const_string_string(parts);
                let content: *const string = get_1_const_string_string(parts);
                {
                    rt::temp!(t_2, string);
                    rt::temp!(t_1, string);
                    Self::WriteFile(
                        this,
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_1.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                        t_2.p(),
                                        dir,
                                        c"/".as_ptr(),
                                    );
                                    t_2.live()
                                },
                                name,
                            );
                            t_1.live()
                        },
                        content,
                    );
                }
                __map_iterator_5ad6::__Cr_op_inc_90a14(&raw mut begin_2);
            }
        }
    }

    pub unsafe fn GenerateImplementation(this: *mut Self, dir: *const string) {
        {
            let mut range_1 = rt::room!(vector_SourceId);
            SourceFileMap::AllSources(&raw mut range_1);
            let ___range2 = rt::guard(&raw mut range_1);
            for file in
                rt::values(vector_SourceId::begin(&raw mut range_1).__i_, vector_SourceId::end(&raw mut range_1).__i_)
            {
                let mut base_filename = rt::room!(string);
                {
                    rt::temp!(t_1, string);
                    rt::temp!(t_2, string);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                        &raw mut base_filename,
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_1.p(), dir, c"/".as_ptr());
                            t_1.live()
                        },
                        {
                            rt::ok!(SourceFileMap::PathFromV8RootWithoutExtension(t_2.p(), file));
                            t_2.live()
                        },
                    );
                }
                let _base_filename = rt::guard(&raw mut base_filename);
                let streams: *mut GlobalContext_PerFileStreams = GlobalContext::GeneratedPerFile(file);
                let mut csa_cc = rt::room!(string);
                stringstream::str__const(&raw mut csa_cc, &raw const (*streams).csa_ccfile);
                let _csa_cc = rt::guard(&raw mut csa_cc);
                // Insert missing builtin includes where the marker is.
                {
                    let pos = string::find_i8_ptr_usize_const(&raw const csa_cc, *BuiltinIncludesMarker.p(), 0);
                    let _cmp = CmpNEImpl_usize_usize(pos, usize::MAX);
                    rt::check!(_cmp, V8_Fatal, c"pos != std::string::npos");
                    let mut includes = rt::room!(string);
                    string::ctor(&raw mut includes);
                    let _includes = rt::guard(&raw mut includes);
                    let mut begin_2 = set_SourceId::begin(&raw mut (*streams).required_builtin_includes);
                    let end_2 = set_SourceId::end(&raw mut (*streams).required_builtin_includes);
                    while op_ne___tree_const_iterator_SourceId_0310_ref(begin_2, end_2) {
                        'next: {
                            let include: *const SourceId =
                                __tree_const_iterator_SourceId_0310::op_deref(&raw const begin_2);
                            // A field built from the layout JSON is positioned at the C++
                            // header that declares it, which has no generated counterpart to
                            // include.
                            if {
                                rt::temp!(t_3, string);
                                !StringEndsWith(SourceFileMap::PathFromV8Root(*include), {
                                    string::ctor_0(t_3.p(), c".tq".as_ptr(), rt::zeroed!(allocator_i8));
                                    t_3.live()
                                })
                            } {
                                break 'next;
                            }
                            let mut include_file = rt::room!(string);
                            rt::ok!(SourceFileMap::PathFromV8RootWithoutExtension(&raw mut include_file, *include));
                            let _include_file = rt::guard(&raw mut include_file);
                            string::op_add_assign_i8_ptr(&raw mut includes, c"#include \"torque-generated/".as_ptr());
                            string::op_add_assign_string_ref(&raw mut includes, &raw const include_file);
                            string::op_add_assign_i8_ptr(&raw mut includes, c"-tq-csa.h\"\n".as_ptr());
                        }
                        __tree_const_iterator_SourceId_0310::op_inc(&raw mut begin_2);
                    }
                    let diff: isize = (string::size(&raw const includes) as isize)
                        .wrapping_sub(rt::strlen(*BuiltinIncludesMarker.p()) as isize);
                    for rule in rt::each(
                        vector_KytheInlineMetadata::begin(&raw mut (*streams).csa_cc_rules).__i_,
                        vector_KytheInlineMetadata::end(&raw mut (*streams).csa_cc_rules).__i_,
                    ) {
                        if (*rule).begin as isize >= pos as isize {
                            (*rule).begin = (*rule).begin.wrapping_add(diff as usize);
                            (*rule).end = (*rule).end.wrapping_add(diff as usize);
                        }
                    }
                    string::replace_usize_usize_string_ref(
                        &raw mut csa_cc,
                        pos,
                        rt::strlen(*BuiltinIncludesMarker.p()),
                        &raw const includes,
                    );
                }
                if GlobalContext::has_kythe_inline_metadata() {
                    rt::large!(ss, stringstream);
                    stringstream::ctor(ss);
                    let _ss = rt::guard(ss);
                    EmitKytheInlineMetadata(
                        (ss as *mut u8).add(16) as *mut ostream,
                        &raw const (*streams).csa_cc_rules,
                    );
                    {
                        rt::temp!(t_4, string);
                        string::op_add_assign_string_ref(&raw mut csa_cc, {
                            stringstream::str__const(t_4.p(), ss);
                            t_4.live()
                        })
                    };
                }
                // TODO(torque-builder): Pass file directly.
                {
                    rt::temp!(t_5, string);
                    Self::WriteFile(
                        this,
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                t_5.p(),
                                &raw const base_filename,
                                c"-tq-csa.cc".as_ptr(),
                            );
                            t_5.live()
                        },
                        &raw const csa_cc,
                    );
                }
                {
                    rt::temp!(t_6, string);
                    rt::temp!(t_7, string);
                    Self::WriteFile(
                        this,
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                t_6.p(),
                                &raw const base_filename,
                                c"-tq-csa.h".as_ptr(),
                            );
                            t_6.live()
                        },
                        {
                            stringstream::str__const(t_7.p(), &raw const (*streams).csa_headerfile);
                            t_7.live()
                        },
                    );
                }
                {
                    rt::temp!(t_8, string);
                    rt::temp!(t_9, string);
                    Self::WriteFile(
                        this,
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                t_8.p(),
                                &raw const base_filename,
                                c"-tq.cc".as_ptr(),
                            );
                            t_8.live()
                        },
                        {
                            stringstream::str__const(t_9.p(), &raw const (*streams).class_definition_ccfile);
                            t_9.live()
                        },
                    );
                }
            }
        }
        {
            rt::temp!(t_10, string);
            rt::temp!(t_11, string);
            Self::WriteFile(
                this,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                        t_10.p(),
                        dir,
                        c"/debug-macros.h".as_ptr(),
                    );
                    t_10.live()
                },
                {
                    stringstream::str__const(t_11.p(), &raw const (*this).debug_macros_h_);
                    t_11.live()
                },
            );
        }
        {
            rt::temp!(t_12, string);
            rt::temp!(t_13, string);
            Self::WriteFile(
                this,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                        t_12.p(),
                        dir,
                        c"/debug-macros.cc".as_ptr(),
                    );
                    t_12.live()
                },
                {
                    stringstream::str__const(t_13.p(), &raw const (*this).debug_macros_cc_);
                    t_13.live()
                },
            );
        }
    }

    pub unsafe fn GenerateMacroFunctionDeclaration(ret: *mut Function, this: *mut Self, macro_: *mut Macro) {
        {
            rt::temp!(t_1, string);
            rt::ok!(Self::GenerateFunction(
                ret,
                this,
                std::ptr::null_mut::<Class>(),
                {
                    if (*this).output_type_ == output_type::kCCDebug {
                        ((**(macro_ as *const *const Callable_vtable)).CCDebugName)(t_1.p(), macro_ as *const Callable);
                    } else {
                        string::__Cr_ctor_string_ref_366d5(t_1.p(), Callable::ExternalName(macro_ as *const Callable));
                    }
                    t_1.live()
                },
                Callable::signature(macro_ as *const Callable),
                Callable::parameter_names(macro_ as *const Callable),
                true,
                std::ptr::null_mut::<vector_string>()
            ));
        }
        let _f = rt::guard(ret);
        // Emit `anchor_anchor` (`/kythe/edge/ref/call`) metadata on standalone
        // `*-tq-csa.{h,cc}` macro declarations/definitions rather than
        // `anchor_defines` (`%/kythe/edge/generates`) because Kythe's `generates`
        // collapsing currently only merges `defines` and incoming calls, not outgoing
        // `ref/call` edges where the generated C++ function is the caller
        // (b/541055917).
        let ident_pos = Declarable::IdentifierPosition(macro_ as *const Declarable);
        if GlobalContext::has_kythe_inline_metadata()
            && (*this).output_type_ == output_type::kCSA
            && SourcePosition::IsValid(&raw const ident_pos)
        {
            let src_begin = ident_pos.start.offset as usize;
            let src_end = ident_pos.end.offset as usize;
            let mut vname_path = rt::room!(string);
            KytheSourceFilePath(&raw mut vname_path, ident_pos.source);
            let _vname_path = rt::guard(&raw mut vname_path);
            {
                rt::temp!(t_3, ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda);
                rt::large_temp!(t_2, __Cr_function_fn_be217);
                Function::SetKytheCallback(ret, {
                    __Cr_function_fn_be217::__Cr_ctor_Lambda_void_Lambda_647_2240d(t_2.p(), {
                        let v_4 = t_3.p();
                        (*v_4).src_begin = src_begin;
                        (*v_4).src_end = src_end;
                        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_4).vname_path, &raw mut vname_path);
                        t_3.live()
                    });
                    t_2.live()
                });
            }
        }
        _f.forget();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda {
    pub src_begin: usize,
    pub src_end: usize,
    pub vname_path: string,
}

impl rt::Destroy for ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda) {
        ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda::dtor(this)
    }
}

pub static Lambda_TYPE_INFO_3a95b: rt::Const<rt::TypeInfo> = rt::Const::new(rt::TypeInfo::new(
    c"ZN2v88internal6torque21ImplementationVisitor32GenerateMacroFunctionDeclarationEPNS1_5MacroEE3$_0",
));

impl ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda {
    #[inline]
    pub unsafe fn torque_ctor_Lambda_ref_56632(this: *mut Self, p1: *const Self) {
        (*this).src_begin = (*p1).src_begin;
        (*this).src_end = (*p1).src_end;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).vname_path, &raw const (*p1).vname_path);
    }

    #[inline]
    pub unsafe fn torque_ctor_Lambda_ref_057d2(this: *mut Self, p1: *mut Self) {
        (*this).src_begin = (*p1).src_begin;
        (*this).src_end = (*p1).src_end;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).vname_path, &raw mut (*p1).vname_path);
    }

    #[inline]
    pub unsafe fn call(this: *const Self, stream: *mut ostream, begin: usize, end: usize) {
        if ContextualVariable_5d6f::HasScope() {
            let streams = *ContextualVariable_5d6f::Get();
            if !streams.is_null() {
                if stream == (&raw mut (*streams).csa_headerfile as *mut u8).add(16) as *mut ostream {
                    {
                        rt::temp!(t_2, string);
                        rt::temp!(t_1, GlobalContext_KytheInlineMetadata);
                        vector_KytheInlineMetadata::push_back(&raw mut (*streams).csa_header_rules, {
                            GlobalContext_KytheInlineMetadata::CallAnchor(
                                t_1.p(),
                                begin,
                                end,
                                (*this).src_begin,
                                (*this).src_end,
                                {
                                    string::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const (*this).vname_path);
                                    t_2.live()
                                },
                            );
                            t_1.live()
                        });
                    }
                } else if stream == (&raw mut (*streams).csa_ccfile as *mut u8).add(16) as *mut ostream {
                    {
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, GlobalContext_KytheInlineMetadata);
                        vector_KytheInlineMetadata::push_back(&raw mut (*streams).csa_cc_rules, {
                            GlobalContext_KytheInlineMetadata::CallAnchor(
                                t_3.p(),
                                begin,
                                end,
                                (*this).src_begin,
                                (*this).src_end,
                                {
                                    string::__Cr_ctor_string_ref_366d5(t_4.p(), &raw const (*this).vname_path);
                                    t_4.live()
                                },
                            );
                            t_3.live()
                        });
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).vname_path); }
}

impl ImplementationVisitor {
    pub unsafe fn GenerateFunction(
        ret: *mut Function,
        this: *mut Self,
        owner: *mut Class,
        name: *const string,
        signature: *const Signature,
        parameter_names: *const vector_Identifier_ptr,
        pass_code_assembler_state: bool,
        generated_parameter_names: *mut vector_string,
    ) {
        {
            rt::temp!(t_1, string);
            Function::ctor(ret, owner, {
                string::__Cr_ctor_string_ref_366d5(t_1.p(), name);
                t_1.live()
            });
        }
        let _f = rt::guard(ret);
        Function::SetInline(ret, false);
        // Set return type.
        // TODO(torque-builder): Consider an overload of SetReturnType that handles
        // this.
        if Type::IsVoidOrNever((*signature).return_type) {
            {
                rt::temp!(t_2, string);
                Function::SetReturnType(ret, {
                    string::ctor_0(t_2.p(), c"void".as_ptr(), rt::zeroed!(allocator_i8));
                    t_2.live()
                });
            }
        } else if (*this).output_type_ == output_type::kCCDebug {
            {
                rt::temp!(t_5, string);
                rt::temp!(t_6, string);
                rt::temp!(t_4, string);
                rt::temp!(t_3, string);
                Function::SetReturnType(ret, {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_3.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                t_4.p(),
                                {
                                    string::ctor_0(t_5.p(), c"Value<".as_ptr(), rt::zeroed!(allocator_i8));
                                    t_5.live()
                                },
                                {
                                    rt::ok!(
                                        ((**((*signature).return_type as *const *const Type_vtable)).GetDebugType)(
                                            t_6.p(),
                                            (*signature).return_type
                                        )
                                    );
                                    t_6.live()
                                },
                            );
                            t_4.live()
                        },
                        c">".as_ptr(),
                    );
                    t_3.live()
                });
            }
        } else {
            {
                rt::temp!(t_7, string);
                Function::SetReturnType(ret, {
                    if ((**((*signature).return_type as *const *const Type_vtable)).IsConstexpr)(
                        (*signature).return_type,
                    ) {
                        rt::ok!(Type::TagglifiedCppTypeName(t_7.p(), (*signature).return_type));
                    } else {
                        rt::ok!(Type::GetGeneratedTypeName(t_7.p(), (*signature).return_type));
                    }
                    t_7.live()
                });
            }
        }
        let mut ignore_first_parameter: bool = true;
        if (*this).output_type_ == output_type::kCCDebug {
            {
                rt::temp!(t_8, string);
                rt::temp!(t_9, string);
                rt::temp!(t_10, string);
                Function::AddParameter(
                    ret,
                    {
                        string::ctor_0(t_8.p(), c"d::MemoryAccessor".as_ptr(), rt::zeroed!(allocator_i8));
                        t_8.live()
                    },
                    {
                        string::ctor_0(t_9.p(), c"accessor".as_ptr(), rt::zeroed!(allocator_i8));
                        t_9.live()
                    },
                    {
                        string::ctor(t_10.p());
                        t_10.live()
                    },
                );
            }
        } else if (*this).output_type_ == output_type::kCSA && pass_code_assembler_state {
            {
                rt::temp!(t_11, string);
                rt::temp!(t_12, string);
                rt::temp!(t_13, string);
                Function::AddParameter(
                    ret,
                    {
                        string::ctor_0(t_11.p(), c"compiler::CodeAssemblerState*".as_ptr(), rt::zeroed!(allocator_i8));
                        t_11.live()
                    },
                    {
                        string::ctor_0(t_12.p(), c"state_".as_ptr(), rt::zeroed!(allocator_i8));
                        t_12.live()
                    },
                    {
                        string::ctor(t_13.p());
                        t_13.live()
                    },
                );
            }
        } else {
            ignore_first_parameter = false;
        }
        let mut i: usize = 0;
        while i < vector_const_Type_ptr::size(Signature::types(signature)) {
            {
                let parameter_type = *vector_const_Type_ptr::op_index_const(Signature::types(signature), i);
                let mut type_ = rt::room!(string);
                string::ctor(&raw mut type_);
                let _type = rt::guard(&raw mut type_);
                if (*this).output_type_ == output_type::kCCDebug {
                    {
                        rt::temp!(t_14, string);
                        string::__Cr_op_assign_string_ref_7549b(&raw mut type_, {
                            rt::ok!(((**(parameter_type as *const *const Type_vtable)).GetDebugType)(
                                t_14.p(),
                                parameter_type
                            ));
                            t_14.live()
                        })
                    };
                } else if ((**(parameter_type as *const *const Type_vtable)).IsConstexpr)(parameter_type) {
                    {
                        rt::temp!(t_15, string);
                        string::__Cr_op_assign_string_ref_7549b(&raw mut type_, {
                            rt::ok!(Type::TagglifiedCppTypeName(t_15.p(), parameter_type));
                            t_15.live()
                        })
                    };
                } else {
                    {
                        rt::temp!(t_16, string);
                        string::__Cr_op_assign_string_ref_7549b(&raw mut type_, {
                            rt::ok!(Type::GetGeneratedTypeName(t_16.p(), parameter_type));
                            t_16.live()
                        })
                    };
                }
                {
                    rt::temp!(t_17, string);
                    rt::temp!(t_19, string);
                    rt::temp!(t_18, string);
                    rt::temp!(t_20, string);
                    Function::AddParameter(
                        ret,
                        {
                            string::__Cr_ctor_string_ref_c350e(t_17.p(), &raw mut type_);
                            t_17.live()
                        },
                        {
                            Self::ExternalParameterName(t_18.p(), this, {
                                if i < vector_Identifier_ptr::size(parameter_names) {
                                    string::__Cr_ctor_string_ref_366d5(
                                        t_19.p(),
                                        &raw const (**vector_Identifier_ptr::op_index_const(parameter_names, i)).value,
                                    );
                                } else {
                                    to_string_usize(t_19.p(), i);
                                }
                                t_19.live()
                            });
                            t_18.live()
                        },
                        {
                            string::ctor(t_20.p());
                            t_20.live()
                        },
                    );
                }
            }
            i = i.wrapping_add(1);
        }
        for label_info in rt::each(
            LabelDeclarationVector::begin(&raw const (*signature).labels).__i_,
            LabelDeclarationVector::end_const(&raw const (*signature).labels).__i_,
        ) {
            if (*this).output_type_ == output_type::kCCDebug {
                {
                    torque_ReportError_i8_array_ref_i8_array_ref_95_38e02(
                        c"Macros that generate runtime code can't have label exits".as_ptr() as *const [i8; 57],
                    );
                    return rt::nothing();
                };
            }
            {
                rt::temp!(t_21, string);
                rt::temp!(t_22, string);
                rt::temp!(t_23, string);
                Function::AddParameter(
                    ret,
                    {
                        string::ctor_0(t_21.p(), c"compiler::CodeAssemblerLabel*".as_ptr(), rt::zeroed!(allocator_i8));
                        t_21.live()
                    },
                    {
                        Self::ExternalLabelName(t_22.p(), this, &raw const (*(*label_info).name).value);
                        t_22.live()
                    },
                    {
                        string::ctor(t_23.p());
                        t_23.live()
                    },
                );
            }
            let mut i: usize = 0;
            for type_ in rt::values(
                vector_const_Type_ptr::begin_const(&raw const (*label_info).types).__i_,
                vector_const_Type_ptr::end_const(&raw const (*label_info).types).__i_,
            ) {
                let mut generated_type_name = rt::room!(string);
                string::ctor(&raw mut generated_type_name);
                let _generated_type_name = rt::guard(&raw mut generated_type_name);
                if Type::StructSupertype(type_).to_bool() {
                    string::op_assign_i8_ptr(
                        &raw mut generated_type_name,
                        c"\n#error no structs allowed in labels\n".as_ptr(),
                    );
                } else {
                    string::op_assign_i8_ptr(
                        &raw mut generated_type_name,
                        c"compiler::TypedCodeAssemblerVariable<".as_ptr(),
                    );
                    {
                        rt::temp!(t_24, string);
                        string::op_add_assign_string_ref(&raw mut generated_type_name, {
                            rt::ok!(Type::GetGeneratedTNodeTypeName(t_24.p(), type_));
                            t_24.live()
                        })
                    };
                    string::op_add_assign_i8_ptr(&raw mut generated_type_name, c">*".as_ptr());
                }
                {
                    rt::temp!(t_25, string);
                    rt::temp!(t_26, string);
                    rt::temp!(t_27, string);
                    Function::AddParameter(
                        ret,
                        {
                            string::__Cr_ctor_string_ref_366d5(t_25.p(), &raw const generated_type_name);
                            t_25.live()
                        },
                        {
                            Self::ExternalLabelParameterName(t_26.p(), this, &raw const (*(*label_info).name).value, i);
                            t_26.live()
                        },
                        {
                            string::ctor(t_27.p());
                            t_27.live()
                        },
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        if !generated_parameter_names.is_null() {
            {
                rt::temp!(t_28, vector_string);
                vector_string::__Cr_op_assign_vector_string_ref_837b1(generated_parameter_names, {
                    Function::GetParameterNames(t_28.p(), ret);
                    t_28.live()
                })
            };
            if ignore_first_parameter {
                vector_string::__Cr_erase___wrap_iter_const_string_ptr_e65ed(
                    generated_parameter_names,
                    __wrap_iter_const_string_ptr::__Cr_new_string_ptr_0___wrap_iter_string_ptr_ref_56_796d6(
                        vector_string::__Cr_begin_723fd(generated_parameter_names),
                    ),
                );
            }
        }
        _f.forget();
    }
}

pub unsafe fn FailCallableLookup(
    reason: *const string,
    name: *const QualifiedName,
    parameter_types: *const vector_const_Type_ptr,
    labels: *const vector_Binding_LocalLabel_ptr,
    candidates: *const vector_Signature,
    inapplicable_generics: *mut vector_pair_GenericCallable_ptr_string,
) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    op_shl_char_traits_i8_i8_ptr(
        rt::ok!(op_shl_vector_const_Type_ptr_ref(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_QualifiedName_ref(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, c"\n".as_ptr()),
                            reason
                        ),
                        c": \n  ".as_ptr()
                    ),
                    name
                ),
                c"(".as_ptr()
            ),
            parameter_types
        )),
        c")".as_ptr(),
    );
    if !vector_Binding_LocalLabel_ptr::empty(labels) {
        op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, c" labels ".as_ptr());
        let mut i: usize = 0;
        while i < vector_Binding_LocalLabel_ptr::size(labels) {
            op_shl_char_traits_i8_i8_ptr(
                rt::ok!(op_shl_vector_const_Type_ptr_ref(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            (stream as *mut u8).add(16) as *mut ostream,
                            Binding_LocalLabel::name(*vector_Binding_LocalLabel_ptr::op_index_const(labels, i))
                        ),
                        c"(".as_ptr()
                    ),
                    &raw const (**vector_Binding_LocalLabel_ptr::op_index_const(labels, i)).base.parameter_types
                )),
                c")".as_ptr(),
            );
            i = i.wrapping_add(1);
        }
    }
    op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, c"\ncandidates are:".as_ptr());
    for signature in rt::each(vector_Signature::begin(candidates).__i_, vector_Signature::end_const(candidates).__i_) {
        op_shl_QualifiedName_ref(
            op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, c"\n  ".as_ptr()),
            name,
        );
        rt::ok!(PrintSignature((stream as *mut u8).add(16) as *mut ostream, signature, false));
    }
    if !vector_pair_GenericCallable_ptr_string::empty(inapplicable_generics) {
        op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            c"\nfailed to instantiate all of these generic declarations:".as_ptr(),
        );
        for failure in rt::each(
            vector_pair_GenericCallable_ptr_string::begin(inapplicable_generics).__i_,
            vector_pair_GenericCallable_ptr_string::end_const(inapplicable_generics).__i_,
        ) {
            let generic = (*failure).first;
            let fail_reason: *const string = &raw const (*failure).second;
            {
                rt::temp!(t_1, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            (stream as *mut u8).add(16) as *mut ostream,
                                            c"\n  ".as_ptr(),
                                        ),
                                        GenericDeclarable_Callable_ptr_6e9c::name(
                                            generic as *const GenericDeclarable_Callable_ptr_6e9c,
                                        ),
                                    ),
                                    c" defined at ".as_ptr(),
                                ),
                                {
                                    PositionAsString(t_1.p(), Declarable::Position(generic as *const Declarable));
                                    t_1.live()
                                },
                            ),
                            c":\n    ".as_ptr(),
                        ),
                        fail_reason,
                    ),
                    c"\n".as_ptr(),
                )
            };
        }
    }
    {
        rt::temp!(t_2, string);
        {
            ReportError_string({
                stringstream::str__const(t_2.p(), stream);
                t_2.live()
            });
            return rt::nothing();
        }
    }
}

pub unsafe fn GetOrCreateSpecialization(key: *const SpecializationKey_GenericCallable) -> *mut Callable {
    let mut specialization = GenericDeclarable_Callable_ptr_6e9c::GetSpecialization(
        (*key).generic as *const GenericDeclarable_Callable_ptr_6e9c,
        &raw const (*key).specialized_types,
    );
    if specialization.to_bool() {
        return *optional_Callable_ptr::op_deref(&raw mut specialization);
    }
    rt::ok!(DeclarationVisitor::SpecializeImplicit(key))
}

impl ImplementationVisitor {
    pub unsafe fn TryLookupLocalValue(this: *mut Self, name: *const string) -> optional_Binding_LocalValue_ptr {
        rt::ok!(BindingsManager_LocalValue::TryLookup(ContextualVariable_6d75::Get(), name))
    }

    pub unsafe fn TryLookupLabel(this: *mut Self, name: *const string) -> optional_Binding_LocalLabel_ptr {
        rt::ok!(BindingsManager_LocalLabel::TryLookup(ContextualVariable_b6f4::Get(), name))
    }

    pub unsafe fn LookupLabel(this: *mut Self, name: *const string) -> *mut Binding_LocalLabel {
        let mut label = rt::ok!(Self::TryLookupLabel(this, name));
        if !label.to_bool() {
            {
                torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_20b0e(
                    c"cannot find label ".as_ptr() as *const [i8; 19],
                    name,
                );
                return rt::nothing();
            };
        }
        *optional_Binding_LocalLabel_ptr::op_deref(&raw mut label)
    }

    pub unsafe fn LookupSimpleLabel(this: *mut Self, name: *const string) -> *mut Block {
        let label = Self::LookupLabel(this, name) as *mut LocalLabel;
        if !vector_const_Type_ptr::empty(&raw const (*label).parameter_types) {
            ReportError_i8_array_ref_d0be(
                c"label ".as_ptr() as *const [i8; 7],
                name,
                c"was expected to have no parameters, but has parameters (".as_ptr() as *const [i8; 57],
                &raw mut (*label).parameter_types,
                c")".as_ptr() as *const [i8; 2],
            );
        }
        (*label).block
    }

    // Try to lookup a callable with the provided argument types. Do not report
    // an error if no matching callable was found, but return false instead.
    // This is used to test the presence of overloaded field accessors.
    pub unsafe fn TestLookupCallable(
        this: *mut Self,
        name: *const QualifiedName,
        parameter_types: *const vector_const_Type_ptr,
    ) -> bool {
        rt::temp!(t_1, vector_Declarable_ptr);
        rt::temp!(t_2, vector_Binding_LocalLabel_ptr);
        rt::temp!(t_3, vector_const_Type_ptr);
        !rt::ok!(Self::LookupCallable_vector_Declarable_ptr_vector_const_Type_ptr_ref(
            this,
            name,
            {
                rt::ok!(Declarations::TryLookup(t_1.p(), name));
                t_1.live()
            },
            parameter_types,
            {
                *t_2.p() = vector_Binding_LocalLabel_ptr::new();
                t_2.live()
            },
            {
                *t_3.p() = vector_const_Type_ptr::new();
                t_3.live()
            },
            true
        ))
        .is_null()
    }

    pub unsafe fn InferSpecializationTypes(
        ret: *mut TypeArgumentInference,
        this: *mut Self,
        generic: *mut GenericCallable,
        explicit_specialization_types: *const vector_const_Type_ptr,
        explicit_arguments: *const vector_const_Type_ptr,
    ) {
        let mut all_arguments = vector_optional_const_Type_ptr::new();
        let _all_arguments = rt::guard(&raw mut all_arguments);
        let parameters: *const ParameterList = &raw const (*GenericDeclarable_Callable_ptr_6e9c::declaration(
            generic as *const GenericDeclarable_Callable_ptr_6e9c,
        ))
        .parameters;
        let mut i: usize = 0;
        while i < (*parameters).implicit_count {
            let mut val = rt::ok!(Self::TryLookupLocalValue(
                this,
                &raw const (**vector_Identifier_ptr::op_index_const(&raw const (*parameters).names, i)).value
            ));
            {
                rt::large_temp!(t_1, LocationReference);
                vector_optional_const_Type_ptr::push_back(
                    &raw mut all_arguments,
                    &mut if val.to_bool() {
                        rt::ok!(LocationReference::ReferencedType({
                            rt::ok!(LocalValue::GetLocationReference(
                                t_1.p(),
                                *optional_Binding_LocalValue_ptr::__Cr_op_deref_42cbc(&raw mut val) as *mut LocalValue,
                                *optional_Binding_LocalValue_ptr::__Cr_op_deref_42cbc(&raw mut val)
                            ));
                            t_1.live()
                        }))
                    } else {
                        optional_const_Type_ptr::new_nullopt_t(nullopt)
                    },
                );
            }
            i = i.wrapping_add(1);
        }
        for explicit_argument in rt::values(
            vector_const_Type_ptr::begin_const(explicit_arguments).__i_,
            vector_const_Type_ptr::end_const(explicit_arguments).__i_,
        ) {
            vector_optional_const_Type_ptr::push_back(
                &raw mut all_arguments,
                &mut optional_const_Type_ptr::__Cr_new_Type_ptr_ref_0_Type_ptr_ref_389_13103(explicit_argument),
            );
        }
        rt::ok!(GenericCallable::InferSpecializationTypes(
            ret,
            generic,
            explicit_specialization_types,
            &raw const all_arguments
        ));
    }

    pub unsafe fn LookupCallable_vector_Declarable_ptr_vector_const_Type_ptr_ref(
        this: *mut Self,
        name: *const QualifiedName,
        declaration_container: *const vector_Declarable_ptr,
        parameter_types: *const vector_const_Type_ptr,
        labels: *const vector_Binding_LocalLabel_ptr,
        specialization_types: *const vector_const_Type_ptr,
        silence_errors: bool,
    ) -> *mut Callable {
        let mut result: *mut Callable = std::ptr::null_mut::<Callable>();
        let mut overloads = vector_Declarable_ptr::new();
        let _overloads = rt::guard(&raw mut overloads);
        let mut overload_signatures = vector_Signature::new();
        let _overload_signatures = rt::guard(&raw mut overload_signatures);
        let mut inapplicable_generics = vector_pair_GenericCallable_ptr_string::new();
        let _inapplicable_generics = rt::guard(&raw mut inapplicable_generics);
        for declarable in rt::values(
            vector_Declarable_ptr::begin_const(declaration_container).__i_,
            vector_Declarable_ptr::end_const(declaration_container).__i_,
        ) {
            let generic = GenericCallable::DynamicCast(declarable);
            if !generic.is_null() {
                let mut inference = rt::room!(TypeArgumentInference);
                rt::ok!(Self::InferSpecializationTypes(
                    &raw mut inference,
                    this,
                    generic,
                    specialization_types,
                    parameter_types
                ));
                let _inference = rt::guard(&raw mut inference);
                if TypeArgumentInference::HasFailed(&raw const inference) {
                    {
                        rt::temp!(t_1, pair_GenericCallable_ptr_string);
                        vector_pair_GenericCallable_ptr_string::push_back(&raw mut inapplicable_generics, {
                            make_pair_bc82(
                                t_1.p(),
                                generic,
                                TypeArgumentInference::GetFailureReason(&raw mut inference),
                            );
                            t_1.live()
                        });
                    }
                    continue;
                }
                vector_Declarable_ptr::__Cr_push_back_Declarable_ptr_ref_3ca5a(
                    &raw mut overloads,
                    &mut (generic as *mut Declarable),
                );
                {
                    rt::temp!(t_3, SpecializationKey_GenericCallable);
                    rt::large_temp!(t_2, Signature);
                    vector_Signature::__Cr_push_back_Signature_ref_4299d(&raw mut overload_signatures, {
                        rt::ok!(DeclarationVisitor::MakeSpecializedSignature(t_2.p(), {
                            let v_4 = t_3.p();
                            (*v_4).generic = generic;
                            TypeArgumentInference::GetResult(&raw mut (*v_4).specialized_types, &raw const inference);
                            t_3.live()
                        }));
                        t_2.live()
                    });
                }
            } else {
                let callable = Callable::DynamicCast(declarable);
                if !callable.is_null() {
                    vector_Declarable_ptr::__Cr_push_back_Declarable_ptr_ref_3ca5a(
                        &raw mut overloads,
                        &mut (callable as *mut Declarable),
                    );
                    vector_Signature::__Cr_push_back_Signature_ref_c10b2(
                        &raw mut overload_signatures,
                        Callable::signature(callable),
                    );
                }
            }
        }
        // Indices of candidates in overloads/overload_signatures.
        let mut candidates = vector_usize::__Cr_new_cdd64();
        let _candidates = rt::guard(&raw mut candidates);
        let mut i: usize = 0;
        while i < vector_Declarable_ptr::size(&raw const overloads) {
            let signature: *const Signature = vector_Signature::op_index(&raw mut overload_signatures, i);
            if rt::ok!(IsCompatibleSignature(signature, parameter_types, vector_Binding_LocalLabel_ptr::size(labels))) {
                vector_usize::__Cr_push_back_usize_ref_fe5c2(&raw mut candidates, &raw const i);
            }
            i = i.wrapping_add(1);
        }
        if vector_Declarable_ptr::__Cr_empty_const_d5d17(&raw const overloads)
            && vector_pair_GenericCallable_ptr_string::empty(&raw const inapplicable_generics)
        {
            if silence_errors {
                return std::ptr::null_mut::<Callable>();
            }
            rt::large!(stream, stringstream);
            stringstream::ctor(stream);
            let _stream = rt::guard(stream);
            op_shl_QualifiedName_ref(
                op_shl_char_traits_i8_i8_ptr(
                    (stream as *mut u8).add(16) as *mut ostream,
                    c"no matching declaration found for ".as_ptr(),
                ),
                name,
            );
            {
                rt::temp!(t_5, string);
                {
                    ReportError_string({
                        stringstream::str__const(t_5.p(), stream);
                        t_5.live()
                    });
                    return rt::nothing();
                }
            }
        } else if vector_usize::__Cr_empty_const_75f48(&raw const candidates) {
            if silence_errors {
                return std::ptr::null_mut::<Callable>();
            }
            {
                rt::temp!(t_6, string);
                rt::temp!(t_7, vector_pair_GenericCallable_ptr_string);
                rt::ok!(FailCallableLookup(
                    {
                        string::ctor_0(
                            t_6.p(),
                            c"cannot find suitable callable with name".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_6.live()
                    },
                    name,
                    parameter_types,
                    labels,
                    &raw const overload_signatures,
                    {
                        vector_pair_GenericCallable_ptr_string::ctor(t_7.p(), &raw const inapplicable_generics);
                        t_7.live()
                    }
                ));
            }
        }
        let is_better_candidate = ImplementationVisitor_LookupCallable_vector_Declarable_ptr_Lambda {
            overload_signatures: &raw mut overload_signatures,
            types: parameter_types,
        };
        let best = *rt::ok!(
            __Cr_min_element___wrap_iter_usize_ptr_Lambda___wrap_iter_usize_ptr___wrap_iter_usize_ptr_Lam_a12ef(
                vector_usize::__Cr_begin_57476(&raw mut candidates),
                vector_usize::__Cr_end_6fc07(&raw mut candidates),
                is_better_candidate
            )
        )
        .__Cr_op_deref_const_b9ac3();
        for candidate in rt::values(
            vector_usize::__Cr_begin_57476(&raw mut candidates).__i_,
            vector_usize::__Cr_end_6fc07(&raw mut candidates).__i_,
        ) {
            if candidate != best
                && !rt::ok!(ImplementationVisitor_LookupCallable_vector_Declarable_ptr_Lambda::call(
                    &raw const is_better_candidate,
                    best,
                    candidate
                ))
            {
                let mut candidate_signatures = vector_Signature::new();
                let _candidate_signatures = rt::guard(&raw mut candidate_signatures);
                vector_Signature::reserve(
                    &raw mut candidate_signatures,
                    vector_usize::__Cr_size_const_9308f(&raw const candidates),
                );
                for i in rt::values(
                    vector_usize::__Cr_begin_57476(&raw mut candidates).__i_,
                    vector_usize::__Cr_end_6fc07(&raw mut candidates).__i_,
                ) {
                    vector_Signature::__Cr_push_back_Signature_ref_c10b2(
                        &raw mut candidate_signatures,
                        vector_Signature::op_index(&raw mut overload_signatures, i),
                    );
                }
                {
                    rt::temp!(t_8, string);
                    rt::temp!(t_9, vector_pair_GenericCallable_ptr_string);
                    rt::ok!(FailCallableLookup(
                        {
                            string::ctor_0(t_8.p(), c"ambiguous callable ".as_ptr(), rt::zeroed!(allocator_i8));
                            t_8.live()
                        },
                        name,
                        parameter_types,
                        labels,
                        &raw const candidate_signatures,
                        {
                            vector_pair_GenericCallable_ptr_string::ctor(t_9.p(), &raw const inapplicable_generics);
                            t_9.live()
                        }
                    ));
                }
            }
        }
        let generic = GenericCallable::DynamicCast(*vector_Declarable_ptr::op_index(&raw mut overloads, best));
        if !generic.is_null() {
            let mut inference = rt::room!(TypeArgumentInference);
            rt::ok!(Self::InferSpecializationTypes(
                &raw mut inference,
                this,
                generic,
                specialization_types,
                parameter_types
            ));
            let _inference_2 = rt::guard(&raw mut inference);
            {
                rt::temp!(t_10, SpecializationKey_GenericCallable);
                result = rt::ok!(GetOrCreateSpecialization({
                    let v_11 = t_10.p();
                    (*v_11).generic = generic;
                    TypeArgumentInference::GetResult(&raw mut (*v_11).specialized_types, &raw const inference);
                    t_10.live()
                }));
            }
        } else {
            result = Callable::cast(*vector_Declarable_ptr::op_index(&raw mut overloads, best));
        }
        let caller_size = vector_const_Type_ptr::size(parameter_types);
        let callee_size: usize = vector_const_Type_ptr::size(Signature::types(Callable::signature(result)))
            .wrapping_sub((*Callable::signature(result)).implicit_count);
        if caller_size != callee_size && !(*Callable::signature(result)).parameter_types.var_args {
            rt::large!(stream, stringstream);
            stringstream::ctor(stream);
            let _stream_2 = rt::guard(stream);
            {
                rt::temp!(t_12, string);
                rt::temp!(t_13, string);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                rt::ok!(op_shl_Callable_ref(
                                    op_shl_char_traits_i8_i8_ptr(
                                        (stream as *mut u8).add(16) as *mut ostream,
                                        c"parameter count mismatch calling ".as_ptr()
                                    ),
                                    result
                                )),
                                c" - expected ".as_ptr(),
                            ),
                            {
                                to_string_usize(t_12.p(), callee_size);
                                t_12.live()
                            },
                        ),
                        c", found ".as_ptr(),
                    ),
                    {
                        to_string_usize(t_13.p(), caller_size);
                        t_13.live()
                    },
                )
            };
            {
                rt::temp!(t_14, string);
                {
                    ReportError_string({
                        stringstream::str__const(t_14.p(), stream);
                        t_14.live()
                    });
                    return rt::nothing();
                }
            }
        }
        result
    }

    pub unsafe fn LookupCallable_vector_Method_ptr(
        this: *mut Self,
        name: *const QualifiedName,
        declaration_container: *const vector_Method_ptr,
        parameter_types: *const vector_const_Type_ptr,
        labels: *const vector_Binding_LocalLabel_ptr,
        specialization_types: *const vector_const_Type_ptr,
        silence_errors: bool,
    ) -> *mut Callable {
        let mut result: *mut Callable = std::ptr::null_mut::<Callable>();
        let mut overloads = vector_Declarable_ptr::new();
        let _overloads = rt::guard(&raw mut overloads);
        let mut overload_signatures = vector_Signature::new();
        let _overload_signatures = rt::guard(&raw mut overload_signatures);
        let mut inapplicable_generics = vector_pair_GenericCallable_ptr_string::new();
        let _inapplicable_generics = rt::guard(&raw mut inapplicable_generics);
        for declarable in rt::values(
            vector_Method_ptr::begin(declaration_container).__i_,
            vector_Method_ptr::end_const(declaration_container).__i_,
        ) {
            let generic = GenericCallable::DynamicCast(declarable as *mut Declarable);
            if !generic.is_null() {
                let mut inference = rt::room!(TypeArgumentInference);
                rt::ok!(Self::InferSpecializationTypes(
                    &raw mut inference,
                    this,
                    generic,
                    specialization_types,
                    parameter_types
                ));
                let _inference = rt::guard(&raw mut inference);
                if TypeArgumentInference::HasFailed(&raw const inference) {
                    {
                        rt::temp!(t_1, pair_GenericCallable_ptr_string);
                        vector_pair_GenericCallable_ptr_string::push_back(&raw mut inapplicable_generics, {
                            make_pair_bc82(
                                t_1.p(),
                                generic,
                                TypeArgumentInference::GetFailureReason(&raw mut inference),
                            );
                            t_1.live()
                        });
                    }
                    continue;
                }
                vector_Declarable_ptr::__Cr_push_back_Declarable_ptr_ref_3ca5a(
                    &raw mut overloads,
                    &mut (generic as *mut Declarable),
                );
                {
                    rt::temp!(t_3, SpecializationKey_GenericCallable);
                    rt::large_temp!(t_2, Signature);
                    vector_Signature::__Cr_push_back_Signature_ref_4299d(&raw mut overload_signatures, {
                        rt::ok!(DeclarationVisitor::MakeSpecializedSignature(t_2.p(), {
                            let v_4 = t_3.p();
                            (*v_4).generic = generic;
                            TypeArgumentInference::GetResult(&raw mut (*v_4).specialized_types, &raw const inference);
                            t_3.live()
                        }));
                        t_2.live()
                    });
                }
            } else {
                let callable = Callable::DynamicCast(declarable as *mut Declarable);
                if !callable.is_null() {
                    vector_Declarable_ptr::__Cr_push_back_Declarable_ptr_ref_3ca5a(
                        &raw mut overloads,
                        &mut (callable as *mut Declarable),
                    );
                    vector_Signature::__Cr_push_back_Signature_ref_c10b2(
                        &raw mut overload_signatures,
                        Callable::signature(callable),
                    );
                }
            }
        }
        // Indices of candidates in overloads/overload_signatures.
        let mut candidates = vector_usize::__Cr_new_cdd64();
        let _candidates = rt::guard(&raw mut candidates);
        let mut i: usize = 0;
        while i < vector_Declarable_ptr::size(&raw const overloads) {
            let signature: *const Signature = vector_Signature::op_index(&raw mut overload_signatures, i);
            if rt::ok!(IsCompatibleSignature(signature, parameter_types, vector_Binding_LocalLabel_ptr::size(labels))) {
                vector_usize::__Cr_push_back_usize_ref_fe5c2(&raw mut candidates, &raw const i);
            }
            i = i.wrapping_add(1);
        }
        if vector_Declarable_ptr::__Cr_empty_const_d5d17(&raw const overloads)
            && vector_pair_GenericCallable_ptr_string::empty(&raw const inapplicable_generics)
        {
            if silence_errors {
                return std::ptr::null_mut::<Callable>();
            }
            rt::large!(stream, stringstream);
            stringstream::ctor(stream);
            let _stream = rt::guard(stream);
            op_shl_QualifiedName_ref(
                op_shl_char_traits_i8_i8_ptr(
                    (stream as *mut u8).add(16) as *mut ostream,
                    c"no matching declaration found for ".as_ptr(),
                ),
                name,
            );
            {
                rt::temp!(t_5, string);
                {
                    ReportError_string({
                        stringstream::str__const(t_5.p(), stream);
                        t_5.live()
                    });
                    return rt::nothing();
                }
            }
        } else if vector_usize::__Cr_empty_const_75f48(&raw const candidates) {
            if silence_errors {
                return std::ptr::null_mut::<Callable>();
            }
            {
                rt::temp!(t_6, string);
                rt::temp!(t_7, vector_pair_GenericCallable_ptr_string);
                rt::ok!(FailCallableLookup(
                    {
                        string::ctor_0(
                            t_6.p(),
                            c"cannot find suitable callable with name".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_6.live()
                    },
                    name,
                    parameter_types,
                    labels,
                    &raw const overload_signatures,
                    {
                        vector_pair_GenericCallable_ptr_string::ctor(t_7.p(), &raw const inapplicable_generics);
                        t_7.live()
                    }
                ));
            }
        }
        let is_better_candidate = ImplementationVisitor_LookupCallable_vector_Method_ptr_Lambda {
            overload_signatures: &raw mut overload_signatures,
            parameter_types,
        };
        let best = *rt::ok!(
            __Cr_min_element___wrap_iter_usize_ptr_Lambda___wrap_iter_usize_ptr___wrap_iter_usize_ptr_Lam_21ddd(
                vector_usize::__Cr_begin_57476(&raw mut candidates),
                vector_usize::__Cr_end_6fc07(&raw mut candidates),
                is_better_candidate
            )
        )
        .__Cr_op_deref_const_b9ac3();
        for candidate in rt::values(
            vector_usize::__Cr_begin_57476(&raw mut candidates).__i_,
            vector_usize::__Cr_end_6fc07(&raw mut candidates).__i_,
        ) {
            if candidate != best
                && !rt::ok!(ImplementationVisitor_LookupCallable_vector_Method_ptr_Lambda::call(
                    &raw const is_better_candidate,
                    best,
                    candidate
                ))
            {
                let mut candidate_signatures = vector_Signature::new();
                let _candidate_signatures = rt::guard(&raw mut candidate_signatures);
                vector_Signature::reserve(
                    &raw mut candidate_signatures,
                    vector_usize::__Cr_size_const_9308f(&raw const candidates),
                );
                for i in rt::values(
                    vector_usize::__Cr_begin_57476(&raw mut candidates).__i_,
                    vector_usize::__Cr_end_6fc07(&raw mut candidates).__i_,
                ) {
                    vector_Signature::__Cr_push_back_Signature_ref_c10b2(
                        &raw mut candidate_signatures,
                        vector_Signature::op_index(&raw mut overload_signatures, i),
                    );
                }
                {
                    rt::temp!(t_8, string);
                    rt::temp!(t_9, vector_pair_GenericCallable_ptr_string);
                    rt::ok!(FailCallableLookup(
                        {
                            string::ctor_0(t_8.p(), c"ambiguous callable ".as_ptr(), rt::zeroed!(allocator_i8));
                            t_8.live()
                        },
                        name,
                        parameter_types,
                        labels,
                        &raw const candidate_signatures,
                        {
                            vector_pair_GenericCallable_ptr_string::ctor(t_9.p(), &raw const inapplicable_generics);
                            t_9.live()
                        }
                    ));
                }
            }
        }
        let generic = GenericCallable::DynamicCast(*vector_Declarable_ptr::op_index(&raw mut overloads, best));
        if !generic.is_null() {
            let mut inference = rt::room!(TypeArgumentInference);
            rt::ok!(Self::InferSpecializationTypes(
                &raw mut inference,
                this,
                generic,
                specialization_types,
                parameter_types
            ));
            let _inference_2 = rt::guard(&raw mut inference);
            {
                rt::temp!(t_10, SpecializationKey_GenericCallable);
                result = rt::ok!(GetOrCreateSpecialization({
                    let v_11 = t_10.p();
                    (*v_11).generic = generic;
                    TypeArgumentInference::GetResult(&raw mut (*v_11).specialized_types, &raw const inference);
                    t_10.live()
                }));
            }
        } else {
            result = Callable::cast(*vector_Declarable_ptr::op_index(&raw mut overloads, best));
        }
        let caller_size = vector_const_Type_ptr::size(parameter_types);
        let callee_size: usize = vector_const_Type_ptr::size(Signature::types(Callable::signature(result)))
            .wrapping_sub((*Callable::signature(result)).implicit_count);
        if caller_size != callee_size && !(*Callable::signature(result)).parameter_types.var_args {
            rt::large!(stream, stringstream);
            stringstream::ctor(stream);
            let _stream_2 = rt::guard(stream);
            {
                rt::temp!(t_12, string);
                rt::temp!(t_13, string);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                rt::ok!(op_shl_Callable_ref(
                                    op_shl_char_traits_i8_i8_ptr(
                                        (stream as *mut u8).add(16) as *mut ostream,
                                        c"parameter count mismatch calling ".as_ptr()
                                    ),
                                    result
                                )),
                                c" - expected ".as_ptr(),
                            ),
                            {
                                to_string_usize(t_12.p(), callee_size);
                                t_12.live()
                            },
                        ),
                        c", found ".as_ptr(),
                    ),
                    {
                        to_string_usize(t_13.p(), caller_size);
                        t_13.live()
                    },
                )
            };
            {
                rt::temp!(t_14, string);
                {
                    ReportError_string({
                        stringstream::str__const(t_14.p(), stream);
                        t_14.live()
                    });
                    return rt::nothing();
                }
            }
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplementationVisitor_LookupCallable_vector_Method_ptr_Lambda {
    pub overload_signatures: *mut vector_Signature,
    pub parameter_types: *const vector_const_Type_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplementationVisitor_LookupCallable_vector_Declarable_ptr_Lambda {
    pub overload_signatures: *mut vector_Signature,
    pub types: *const vector_const_Type_ptr,
}

impl ImplementationVisitor_LookupCallable_vector_Declarable_ptr_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: usize, b: usize) -> bool {
        rt::temp!(t_2, vector_const_Type_ptr);
        rt::temp!(t_1, ParameterDifference);
        rt::temp!(t_4, vector_const_Type_ptr);
        rt::temp!(t_3, ParameterDifference);
        ParameterDifference::StrictlyBetterThan(
            {
                rt::ok!(ParameterDifference::ctor(
                    t_1.p(),
                    {
                        Signature::GetExplicitTypes(
                            t_2.p(),
                            vector_Signature::op_index((*this).overload_signatures, a),
                        );
                        t_2.live()
                    },
                    (*this).types
                ));
                t_1.live()
            },
            {
                rt::ok!(ParameterDifference::ctor(
                    t_3.p(),
                    {
                        Signature::GetExplicitTypes(
                            t_4.p(),
                            vector_Signature::op_index((*this).overload_signatures, b),
                        );
                        t_4.live()
                    },
                    (*this).types
                ));
                t_3.live()
            },
        )
    }
}

impl ImplementationVisitor_LookupCallable_vector_Method_ptr_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: usize, b: usize) -> bool {
        rt::temp!(t_2, vector_const_Type_ptr);
        rt::temp!(t_1, ParameterDifference);
        rt::temp!(t_4, vector_const_Type_ptr);
        rt::temp!(t_3, ParameterDifference);
        ParameterDifference::StrictlyBetterThan(
            {
                rt::ok!(ParameterDifference::ctor(
                    t_1.p(),
                    {
                        Signature::GetExplicitTypes(
                            t_2.p(),
                            vector_Signature::op_index((*this).overload_signatures, a),
                        );
                        t_2.live()
                    },
                    (*this).parameter_types
                ));
                t_1.live()
            },
            {
                rt::ok!(ParameterDifference::ctor(
                    t_3.p(),
                    {
                        Signature::GetExplicitTypes(
                            t_4.p(),
                            vector_Signature::op_index((*this).overload_signatures, b),
                        );
                        t_4.live()
                    },
                    (*this).parameter_types
                ));
                t_3.live()
            },
        )
    }
}

impl ImplementationVisitor {
    pub unsafe fn LookupCallable_vector_Declarable_ptr(
        this: *mut Self,
        name: *const QualifiedName,
        declaration_container: *const vector_Declarable_ptr,
        arguments: *const Arguments,
        specialization_types: *const vector_const_Type_ptr,
    ) -> *mut Callable {
        rt::temp!(t_1, vector_const_Type_ptr);
        rt::ok!(Self::LookupCallable_vector_Declarable_ptr_vector_const_Type_ptr_ref(
            this,
            name,
            declaration_container,
            {
                VisitResultVector::ComputeTypeVector(t_1.p(), &raw const (*arguments).parameters);
                t_1.live()
            },
            &raw const (*arguments).labels,
            specialization_types,
            false
        ))
    }

    pub unsafe fn LookupMethod(
        this: *mut Self,
        name: *const string,
        receiver_type: *const AggregateType,
        arguments: *const Arguments,
        specialization_types: *const vector_const_Type_ptr,
    ) -> *mut Method {
        let mut types = rt::room!(vector_const_Type_ptr);
        VisitResultVector::ComputeTypeVector(&raw mut types, &raw const (*arguments).parameters);
        let _types = rt::guard(&raw mut types);
        vector_const_Type_ptr::insert(
            &raw mut types,
            __wrap_iter_const_Type_ptr_ptr::new_Type_ptr_ptr_0(vector_const_Type_ptr::begin(&raw mut types)),
            &mut (receiver_type as *const Type),
        );
        {
            rt::temp!(t_4, vector_string);
            rt::temp!(t_2, string);
            rt::temp!(t_1, QualifiedName);
            rt::temp!(t_3, vector_Method_ptr);
            Method::cast(rt::ok!(Self::LookupCallable_vector_Method_ptr(
                this,
                {
                    QualifiedName::ctor_vector_string(
                        t_1.p(),
                        {
                            *t_4.p() = vector_string::__Cr_new_47bef();
                            t_4.live()
                        },
                        {
                            string::__Cr_ctor_string_ref_366d5(t_2.p(), name);
                            t_2.live()
                        },
                    );
                    t_1.live()
                },
                {
                    rt::ok!(AggregateType::Methods(t_3.p(), receiver_type, name));
                    t_3.live()
                },
                &raw const types,
                &raw const (*arguments).labels,
                specialization_types,
                false
            )) as *mut Declarable)
        }
    }

    pub unsafe fn GetCommonType(this: *mut Self, left: *const Type, right: *const Type) -> *const Type {
        let mut common_type = std::ptr::null::<Type>();
        if rt::ok!(IsAssignableFrom(left, right)) {
            common_type = left;
        } else if rt::ok!(IsAssignableFrom(right, left)) {
            common_type = right;
        } else {
            common_type = rt::ok!(TypeOracle::GetUnionType_Type_ptr(left, right));
        }
        common_type = ((**(common_type as *const *const Type_vtable)).NonConstexprVersion)(common_type);
        common_type
    }

    pub unsafe fn GenerateCopy(ret: *mut VisitResult, this: *mut Self, to_copy: *const VisitResult) {
        if VisitResult::IsOnStack(to_copy) {
            VisitResult::ctor_Type_ptr_StackRange(
                ret,
                VisitResult::type_(to_copy),
                rt::ok!(CfgAssembler::Peek(
                    Self::assembler(this),
                    *VisitResult::stack_range(to_copy),
                    optional_const_Type_ptr::new_const_Type_ptr_0(VisitResult::type_(to_copy))
                )),
            );
            return;
        }
        VisitResult::torque_ctor_VisitResult_ref_dcf38(ret, to_copy);
    }

    pub unsafe fn Visit_StructExpression_ptr(ret: *mut VisitResult, this: *mut Self, expr: *mut StructExpression) {
        let mut stack_scope = ImplementationVisitor_StackScope::new(this);
        let _stack_scope = rt::guard(&raw mut stack_scope);
        let initializers: *mut vector_NameAndExpression = &raw mut (*expr).initializers;
        let mut values = vector_VisitResult::new();
        let _values = rt::guard(&raw mut values);
        let mut term_argument_types = vector_const_Type_ptr::new();
        let _term_argument_types = rt::guard(&raw mut term_argument_types);
        vector_VisitResult::reserve(&raw mut values, vector_NameAndExpression::size(initializers));
        vector_const_Type_ptr::reserve(&raw mut term_argument_types, vector_NameAndExpression::size(initializers));
        // Compute values and types of all initializer arguments
        for initializer in rt::each(
            vector_NameAndExpression::begin(initializers).__i_,
            vector_NameAndExpression::end(initializers).__i_,
        ) {
            let mut value = rt::room!(VisitResult);
            rt::ok!(Self::Visit_Expression_ptr(&raw mut value, this, (*initializer).expression));
            let _value = rt::guard(&raw mut value);
            vector_VisitResult::__Cr_push_back_VisitResult_ref_b85de(&raw mut values, &raw const value);
            vector_const_Type_ptr::__Cr_push_back_Type_ptr_ref_9538b(
                &raw mut term_argument_types,
                &mut VisitResult::type_(&raw const value),
            );
        }
        // Compute and check struct type from given struct name and argument types
        let type_ = rt::ok!(TypeVisitor::ComputeTypeForStructExpression((*expr).type_, &raw const term_argument_types));
        let struct_type = StructType::torque_DynamicCast_TypeBase_ptr_9dac5(type_ as *const TypeBase);
        if !struct_type.is_null() {
            rt::ok!(Self::CheckInitializersWellformed_Field(
                this,
                AggregateType::name(struct_type as *const AggregateType),
                rt::ok!(AggregateType::fields(struct_type as *const AggregateType)),
                initializers,
                false
            ));
            // Implicitly convert values and thereby build the struct on the stack
            let mut struct_range = CfgAssembler::TopRange(Self::assembler(this), 0);
            let fields: *const vector_Field = rt::ok!(AggregateType::fields(struct_type as *const AggregateType));
            let mut i: usize = 0;
            while i < vector_VisitResult::size(&raw const values) {
                {
                    rt::temp!(t_2, VisitResult);
                    rt::temp!(t_1, VisitResult);
                    rt::ok!(Self::GenerateImplicitConvert(
                        t_1.p(),
                        this,
                        (*vector_Field::op_index_const(fields, i)).name_and_type.type_,
                        {
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                t_2.p(),
                                vector_VisitResult::op_index(&raw mut values, i),
                            );
                            t_2.live()
                        }
                    ));
                    let a_3 = t_1.live();
                    VisitResult::torque_op_assign_VisitResult_ref_6850e(
                        vector_VisitResult::op_index(&raw mut values, i),
                        a_3,
                    )
                };
                StackRange::Extend(
                    &raw mut struct_range,
                    *VisitResult::stack_range(vector_VisitResult::op_index(&raw mut values, i)),
                );
                i = i.wrapping_add(1);
            }
            {
                rt::temp!(t_4, VisitResult);
                rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut stack_scope, {
                    VisitResult::ctor_Type_ptr_StackRange(t_4.p(), struct_type as *const Type, struct_range);
                    t_4.live()
                }));
            }
        } else {
            let bitfield_struct_type = BitFieldStructType::cast(type_ as *const TypeBase);
            // Create a zero and cast it to the desired bitfield struct type.
            let mut result = rt::room!(VisitResult);
            {
                rt::temp!(t_5, string);
                VisitResult::ctor_Type_ptr_string_ref(&raw mut result, rt::ok!(TypeOracle::GetConstInt32Type()), {
                    string::ctor_0(t_5.p(), c"0".as_ptr(), rt::zeroed!(allocator_i8));
                    t_5.live()
                });
            }
            let _result = rt::guard(&raw mut result);
            {
                rt::temp!(t_7, VisitResult);
                rt::temp!(t_6, VisitResult);
                VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut result, {
                    rt::ok!(Self::GenerateImplicitConvert(t_6.p(), this, rt::ok!(TypeOracle::GetInt32Type()), {
                        VisitResult::torque_ctor_VisitResult_ref_dcf38(t_7.p(), &raw const result);
                        t_7.live()
                    }));
                    t_6.live()
                })
            };
            {
                rt::temp!(t_9, string);
                rt::temp!(t_12, [VisitResult; 1]);
                rt::temp!(t_10, Arguments);
                rt::temp!(t_14, vector_const_Type_ptr);
                rt::temp!(t_8, VisitResult);
                VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut result, {
                    rt::ok!(Self::GenerateCall(
                        t_8.p(),
                        this,
                        {
                            string::ctor_0(t_9.p(), c"Unsigned".as_ptr(), rt::zeroed!(allocator_i8));
                            t_9.live()
                        },
                        {
                            {
                                let v_11 = t_10.p();
                                VisitResultVector::ctor_initializer_list_VisitResult(
                                    &raw mut (*v_11).parameters,
                                    initializer_list_VisitResult {
                                        __begin_: {
                                            let a_13 = t_12.p() as *mut VisitResult;
                                            VisitResult::torque_ctor_VisitResult_ref_dcf38(a_13, &raw const result);
                                            t_12.live()
                                        } as *const VisitResult,
                                        __size_: 1,
                                    },
                                );
                                (*v_11).labels = vector_Binding_LocalLabel_ptr::new();
                            }
                            t_10.live()
                        },
                        {
                            *t_14.p() = vector_const_Type_ptr::new();
                            t_14.live()
                        },
                        false
                    ));
                    t_8.live()
                })
            };
            {
                rt::temp!(t_16, string);
                rt::temp!(t_19, [VisitResult; 1]);
                rt::temp!(t_17, Arguments);
                let mut t_22 = rt::room!([*const Type; 1]);
                rt::temp!(t_21, vector_const_Type_ptr);
                rt::temp!(t_15, VisitResult);
                VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut result, {
                    rt::ok!(Self::GenerateCall(
                        t_15.p(),
                        this,
                        {
                            string::ctor_0(t_16.p(), c"%RawDownCast".as_ptr(), rt::zeroed!(allocator_i8));
                            t_16.live()
                        },
                        {
                            {
                                let v_18 = t_17.p();
                                VisitResultVector::ctor_initializer_list_VisitResult(
                                    &raw mut (*v_18).parameters,
                                    initializer_list_VisitResult {
                                        __begin_: {
                                            let a_20 = t_19.p() as *mut VisitResult;
                                            VisitResult::torque_ctor_VisitResult_ref_dcf38(a_20, &raw const result);
                                            t_19.live()
                                        } as *const VisitResult,
                                        __size_: 1,
                                    },
                                );
                                (*v_18).labels = vector_Binding_LocalLabel_ptr::new();
                            }
                            t_17.live()
                        },
                        {
                            vector_const_Type_ptr::ctor_initializer_list_const_Type_ptr(
                                t_21.p(),
                                initializer_list_const_Type_ptr {
                                    __begin_: {
                                        t_22 = [bitfield_struct_type as *const Type];
                                        &raw const t_22
                                    } as *const *const Type,
                                    __size_: 1,
                                },
                            );
                            t_21.live()
                        },
                        false
                    ));
                    t_15.live()
                })
            };
            // Set each field in the result. If these fields are constexpr, then all of
            // this initialization will end up reduced to a single value during TurboFan
            // optimization.
            let mut initialized_bits: usize = 0;
            let mut i: usize = 0;
            while i < vector_VisitResult::size(&raw const values) {
                {
                    let mut position_scope = rt::room!(ContextualVariable_e4cb_Scope);
                    ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(
                        &raw mut position_scope,
                        &raw mut (*(*vector_NameAndExpression::op_index(initializers, i)).name).base.pos,
                    );
                    let _position_scope = rt::guard(&raw mut position_scope);
                    let field: *const BitField = rt::ok!(BitFieldStructType::LookupField(
                        bitfield_struct_type,
                        &raw const (*(*vector_NameAndExpression::op_index(initializers, i)).name).value
                    ));
                    let mask: usize = (!0usize)
                        .wrapping_shr(64i32.wrapping_sub((*field).num_bits) as u32)
                        .wrapping_shl((*field).offset as u32);
                    if (initialized_bits & mask) != 0 {
                        {
                            torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_e643f(
                                c"Overlapping bitfield initializer: ".as_ptr() as *const [i8; 35],
                                &raw mut (*(*vector_NameAndExpression::op_index(initializers, i)).name).value,
                            );
                            return rt::nothing();
                        };
                    }
                    initialized_bits |= mask;
                    {
                        rt::temp!(t_24, VisitResult);
                        rt::temp!(t_23, VisitResult);
                        rt::ok!(Self::GenerateImplicitConvert(t_23.p(), this, (*field).name_and_type.type_, {
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                t_24.p(),
                                vector_VisitResult::op_index(&raw mut values, i),
                            );
                            t_24.live()
                        }));
                        let a_25 = t_23.live();
                        VisitResult::torque_op_assign_VisitResult_ref_6850e(
                            vector_VisitResult::op_index(&raw mut values, i),
                            a_25,
                        )
                    };
                    {
                        rt::temp!(t_27, VisitResult);
                        rt::temp!(t_28, VisitResult);
                        rt::temp!(t_26, VisitResult);
                        VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut result, {
                            rt::ok!(Self::GenerateSetBitField(
                                t_26.p(),
                                this,
                                bitfield_struct_type as *const Type,
                                field,
                                {
                                    VisitResult::torque_ctor_VisitResult_ref_dcf38(t_27.p(), &raw const result);
                                    t_27.live()
                                },
                                {
                                    VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                        t_28.p(),
                                        vector_VisitResult::op_index(&raw mut values, i),
                                    );
                                    t_28.live()
                                },
                                true
                            ));
                            t_26.live()
                        })
                    };
                }
                i = i.wrapping_add(1);
            }
            {
                rt::temp!(t_29, VisitResult);
                rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut stack_scope, {
                    VisitResult::torque_ctor_VisitResult_ref_dcf38(t_29.p(), &raw const result);
                    t_29.live()
                }));
            }
        }
    }

    pub unsafe fn GenerateSetBitField(
        ret: *mut VisitResult,
        this: *mut Self,
        bitfield_struct_type: *const Type,
        bitfield: *const BitField,
        bitfield_struct: *mut VisitResult,
        value: *mut VisitResult,
        starts_as_zero: bool,
    ) {
        {
            rt::temp!(t_1, VisitResult);
            rt::ok!(Self::GenerateCopy(t_1.p(), this, bitfield_struct));
            t_1.live()
        };
        {
            rt::temp!(t_2, VisitResult);
            rt::ok!(Self::GenerateCopy(t_2.p(), this, value));
            t_2.live()
        };
        {
            rt::temp!(t_4, BitField);
            rt::temp!(t_3, StoreBitFieldInstruction);
            rt::temp!(t_5, Instruction);
            rt::ok!(CfgAssembler::Emit(Self::assembler(this), {
                *t_5.p() = Instruction::new_StoreBitFieldInstruction({
                    StoreBitFieldInstruction::ctor_Type_ptr(
                        t_3.p(),
                        bitfield_struct_type,
                        {
                            BitField::torque_ctor_BitField_ref_107a4(t_4.p(), bitfield);
                            t_4.live()
                        },
                        starts_as_zero,
                    );
                    t_3.live()
                });
                t_5.live()
            }));
        }
        VisitResult::ctor_Type_ptr_StackRange(
            ret,
            bitfield_struct_type,
            CfgAssembler::TopRange(Self::assembler(this), 1),
        );
    }

    pub unsafe fn GetLocationReference(ret: *mut LocationReference, this: *mut Self, location: *mut Expression) {
        match (*location).base.kind {
            ast_node_kind::kIdentifierExpression => {
                rt::ok!(Self::GetLocationReference_IdentifierExpression_ptr(
                    ret,
                    this,
                    location as *mut IdentifierExpression
                ));
            }
            ast_node_kind::kFieldAccessExpression => {
                rt::ok!(Self::GetLocationReference_FieldAccessExpression_ptr(
                    ret,
                    this,
                    location as *mut FieldAccessExpression
                ));
            }
            ast_node_kind::kElementAccessExpression => {
                rt::ok!(Self::GetLocationReference_ElementAccessExpression_ptr(
                    ret,
                    this,
                    location as *mut ElementAccessExpression
                ));
            }
            ast_node_kind::kDereferenceExpression => {
                rt::ok!(Self::GetLocationReference_DereferenceExpression_ptr(
                    ret,
                    this,
                    location as *mut DereferenceExpression
                ));
            }
            _ => {
                rt::temp!(t_1, VisitResult);
                rt::temp!(t_2, string);
                LocationReference::Temporary(
                    ret,
                    {
                        rt::ok!(Self::Visit_Expression_ptr(t_1.p(), this, location));
                        t_1.live()
                    },
                    {
                        string::ctor_0(t_2.p(), c"expression".as_ptr(), rt::zeroed!(allocator_i8));
                        t_2.live()
                    },
                );
            }
        }
    }

    pub unsafe fn GetLocationReference_FieldAccessExpression_ptr(
        ret: *mut LocationReference,
        this: *mut Self,
        expr: *mut FieldAccessExpression,
    ) {
        {
            rt::large_temp!(t_1, LocationReference);
            rt::ok!(Self::GenerateFieldAccess(
                ret,
                this,
                {
                    rt::ok!(Self::GetLocationReference(t_1.p(), this, (*expr).object));
                    t_1.live()
                },
                &raw const (*(*expr).field).value,
                false,
                optional_SourcePosition::__Cr_new_SourcePosition_ref_0_SourcePosition_ref_389_14fd3(
                    &raw mut (*(*expr).field).base.pos
                )
            ));
        }
    }

    pub unsafe fn GenerateFieldAccess(
        ret: *mut LocationReference,
        this: *mut Self,
        reference: *mut LocationReference,
        fieldname: *const string,
        ignore_stuct_field_constness: bool,
        mut pos: optional_SourcePosition,
    ) {
        if LocationReference::IsVariableAccess(reference)
            && Type::StructSupertype(VisitResult::type_(LocationReference::variable(reference))).to_bool()
        {
            let type_ = *optional_const_StructType_ptr::__Cr_op_deref_44bd5(&mut Type::StructSupertype(
                VisitResult::type_(LocationReference::variable(reference)),
            ));
            let field: *const Field = rt::ok!(AggregateType::LookupField(type_ as *const AggregateType, fieldname));
            if GlobalContext::collect_language_server_data()
                && __optional_storage_base_SourcePosition::__Cr_has_value_const_139c1(
                    &raw const pos.base.base.base.base.base,
                )
            {
                LanguageServerData::AddDefinition(
                    *optional_SourcePosition::__Cr_op_deref_2d8c7(&raw mut pos),
                    (*field).pos,
                );
            }
            if GlobalContext::collect_kythe_data()
                && __optional_storage_base_SourcePosition::__Cr_has_value_const_139c1(
                    &raw const pos.base.base.base.base.base,
                )
            {
                KytheData::AddClassFieldUse(*optional_SourcePosition::__Cr_op_deref_2d8c7(&raw mut pos), field);
            }
            if (*field).const_qualified {
                let mut t_value = rt::room!(VisitResult);
                {
                    rt::temp!(t_1, VisitResult);
                    rt::ok!(ProjectStructField(
                        &raw mut t_value,
                        {
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                t_1.p(),
                                LocationReference::variable(reference),
                            );
                            t_1.live()
                        },
                        fieldname
                    ));
                }
                let _t_value = rt::guard(&raw mut t_value);
                {
                    rt::temp!(t_2, VisitResult);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, string);
                    LocationReference::Temporary(
                        ret,
                        {
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(t_2.p(), &raw const t_value);
                            t_2.live()
                        },
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8(
                                        t_4.p(),
                                        c"for constant field '".as_ptr(),
                                        &raw const (*field).name_and_type.name,
                                    );
                                    t_4.live()
                                },
                                c"'".as_ptr(),
                            );
                            t_3.live()
                        },
                    );
                }
                return;
            } else {
                {
                    rt::temp!(t_6, VisitResult);
                    rt::temp!(t_5, VisitResult);
                    LocationReference::VariableAccess(
                        ret,
                        {
                            rt::ok!(ProjectStructField(
                                t_5.p(),
                                {
                                    VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                        t_6.p(),
                                        LocationReference::variable(reference),
                                    );
                                    t_6.live()
                                },
                                fieldname
                            ));
                            t_5.live()
                        },
                        optional_Binding_LocalValue_ptr::new_nullopt_t(nullopt),
                    );
                }
                return;
            }
        }
        if LocationReference::IsTemporary(reference)
            && Type::StructSupertype(VisitResult::type_(LocationReference::temporary(reference))).to_bool()
        {
            if GlobalContext::collect_language_server_data()
                && __optional_storage_base_SourcePosition::__Cr_has_value_const_139c1(
                    &raw const pos.base.base.base.base.base,
                )
            {
                let type_ = *optional_const_StructType_ptr::__Cr_op_deref_44bd5(&mut Type::StructSupertype(
                    VisitResult::type_(LocationReference::temporary(reference)),
                ));
                let field: *const Field = rt::ok!(AggregateType::LookupField(type_ as *const AggregateType, fieldname));
                LanguageServerData::AddDefinition(
                    *optional_SourcePosition::__Cr_op_deref_2d8c7(&raw mut pos),
                    (*field).pos,
                );
            }
            {
                rt::temp!(t_8, VisitResult);
                rt::temp!(t_7, VisitResult);
                rt::temp!(t_9, string);
                LocationReference::Temporary(
                    ret,
                    {
                        rt::ok!(ProjectStructField(
                            t_7.p(),
                            {
                                VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                    t_8.p(),
                                    LocationReference::temporary(reference),
                                );
                                t_8.live()
                            },
                            fieldname
                        ));
                        t_7.live()
                    },
                    {
                        string::__Cr_ctor_string_ref_366d5(
                            t_9.p(),
                            LocationReference::temporary_description(reference),
                        );
                        t_9.live()
                    },
                );
            }
            return;
        }
        let mut referenced_type = rt::ok!(LocationReference::ReferencedType(reference));
        if referenced_type.to_bool() {
            if TypeBase::IsBitFieldStructType(
                *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut referenced_type) as *const TypeBase
            ) {
                let bitfield_struct = BitFieldStructType::cast(*optional_const_Type_ptr::__Cr_op_deref_e21cc(
                    &raw mut referenced_type,
                ) as *const TypeBase);
                let field: *const BitField = rt::ok!(BitFieldStructType::LookupField(bitfield_struct, fieldname));
                {
                    rt::temp!(t_10, BitField);
                    LocationReference::BitFieldAccess(ret, reference, {
                        BitField::torque_ctor_BitField_ref_107a4(t_10.p(), field);
                        t_10.live()
                    });
                }
                return;
            }
            let type_wrapped_in_smi = Type::MatchUnaryGeneric(
                *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut referenced_type),
                rt::ok!(TypeOracle::GetSmiTaggedGeneric()),
            );
            if type_wrapped_in_smi.to_bool() {
                let bitfield_struct = BitFieldStructType::DynamicCast(*optional_const_Type_ptr::op_deref_const(
                    &raw const type_wrapped_in_smi,
                ) as *const TypeBase);
                if bitfield_struct.is_null() {
                    {
                        torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_141ed(c"When a value of type SmiTagged<T> is used in a field access expression, T is expected to be a bitfield struct type. Instead, T is ".as_ptr() as *const [i8; 131], *optional_const_Type_ptr::op_deref_const(&raw const type_wrapped_in_smi));
                        return rt::nothing();
                    };
                }
                let field: *const BitField = rt::ok!(BitFieldStructType::LookupField(bitfield_struct, fieldname));
                {
                    rt::temp!(t_11, BitField);
                    LocationReference::BitFieldAccess(ret, reference, {
                        BitField::torque_ctor_BitField_ref_107a4(t_11.p(), field);
                        t_11.live()
                    });
                }
                return;
            }
        }
        if LocationReference::IsHeapReference(reference) {
            let mut ref_ = rt::room!(VisitResult);
            VisitResult::torque_ctor_VisitResult_ref_dcf38(&raw mut ref_, LocationReference::heap_reference(reference));
            let _ref = rt::guard(&raw mut ref_);
            let mut is_const = false;
            let mut generic_type =
                rt::ok!(TypeOracle::MatchReferenceGeneric(VisitResult::type_(&raw const ref_), &raw mut is_const));
            if !generic_type.to_bool() {
                {
                    rt::temp!(t_12, string);
                    {
                        torque_ReportError_i8_array_ref_string_i8_array_ref_string_ref_95_30570(c"Left-hand side of field access expression is marked as a reference but is not of type Reference<...>. Found type: ".as_ptr() as *const [i8; 115], {
                        rt::ok!(Type::ToString(t_12.p(), VisitResult::type_(&raw const ref_)));
                        t_12.live()
                    });
                        return rt::nothing();
                    }
                }
            }
            let mut struct_type =
                Type::StructSupertype(*optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut generic_type));
            if struct_type.to_bool() {
                let field: *const Field = rt::ok!(AggregateType::LookupField(
                    *optional_const_StructType_ptr::__Cr_op_deref_6ef23(&raw mut struct_type) as *const AggregateType,
                    fieldname
                ));
                // Update the Reference's type to refer to the field type within the
                // struct.
                VisitResult::SetType(
                    &raw mut ref_,
                    rt::ok!(TypeOracle::GetReferenceType(
                        (*field).name_and_type.type_,
                        is_const || ((*field).const_qualified && !ignore_stuct_field_constness)
                    )),
                );
                if !(*field).offset.base.base.base.base.base.__Cr_has_value_const_ae4cb() {
                    {
                        rt::temp!(t_13, MessageBuilder);
                        {
                            MessageBuilder::Throw({
                                torque_Error_i8_array_ref_i8_array_ref_80_b1e46(
                                    t_13.p(),
                                    c"accessing field with unknown offset".as_ptr() as *const [i8; 36],
                                );
                                t_13.live()
                            });
                            return rt::nothing();
                        }
                    }
                }
                if *optional_usize::__Cr_op_deref_const_9e2d4(&raw const (*field).offset) != 0 {
                    // Copy the Reference struct up the stack and update the new copy's
                    // |offset| value to point to the struct field.
                    let mut scope = ImplementationVisitor_StackScope::new(this);
                    let _scope = rt::guard(&raw mut scope);
                    {
                        rt::temp!(t_14, VisitResult);
                        VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut ref_, {
                            rt::ok!(Self::GenerateCopy(t_14.p(), this, &raw const ref_));
                            t_14.live()
                        })
                    };
                    let mut ref_offset = rt::room!(VisitResult);
                    {
                        rt::temp!(t_15, VisitResult);
                        rt::temp!(t_16, string);
                        rt::ok!(ProjectStructField(
                            &raw mut ref_offset,
                            {
                                VisitResult::torque_ctor_VisitResult_ref_dcf38(t_15.p(), &raw const ref_);
                                t_15.live()
                            },
                            {
                                string::ctor_0(t_16.p(), c"offset".as_ptr(), rt::zeroed!(allocator_i8));
                                t_16.live()
                            }
                        ));
                    }
                    let _ref_offset = rt::guard(&raw mut ref_offset);
                    let mut struct_offset = rt::room!(VisitResult);
                    {
                        rt::temp!(t_18, string);
                        VisitResult::ctor_Type_ptr_string_ref(
                            &raw mut struct_offset,
                            {
                                let this_17 = rt::ok!(TypeOracle::GetIntPtrType());
                                ((**(this_17 as *const *const Type_vtable)).ConstexprVersion)(this_17)
                            },
                            {
                                to_string_usize(
                                    t_18.p(),
                                    *optional_usize::__Cr_op_deref_const_9e2d4(&raw const (*field).offset),
                                );
                                t_18.live()
                            },
                        );
                    }
                    let _struct_offset = rt::guard(&raw mut struct_offset);
                    let mut updated_offset = rt::room!(VisitResult);
                    {
                        rt::temp!(t_19, string);
                        rt::temp!(t_22, [VisitResult; 2]);
                        rt::temp!(t_20, Arguments);
                        rt::temp!(t_24, vector_const_Type_ptr);
                        rt::ok!(Self::GenerateCall(
                            &raw mut updated_offset,
                            this,
                            {
                                string::ctor_0(t_19.p(), c"+".as_ptr(), rt::zeroed!(allocator_i8));
                                t_19.live()
                            },
                            {
                                {
                                    let v_21 = t_20.p();
                                    VisitResultVector::ctor_initializer_list_VisitResult(
                                        &raw mut (*v_21).parameters,
                                        initializer_list_VisitResult {
                                            __begin_: {
                                                {
                                                    let a_23 = t_22.p() as *mut VisitResult;
                                                    VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                                        a_23,
                                                        &raw const ref_offset,
                                                    );
                                                    VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                                        a_23.add(1),
                                                        &raw const struct_offset,
                                                    );
                                                }
                                                t_22.live()
                                            }
                                                as *const VisitResult,
                                            __size_: 2,
                                        },
                                    );
                                    (*v_21).labels = vector_Binding_LocalLabel_ptr::new();
                                }
                                t_20.live()
                            },
                            {
                                *t_24.p() = vector_const_Type_ptr::new();
                                t_24.live()
                            },
                            false
                        ));
                    }
                    let _updated_offset = rt::guard(&raw mut updated_offset);
                    rt::ok!(CfgAssembler::Poke(
                        Self::assembler(this),
                        *VisitResult::stack_range(&raw const ref_offset),
                        *VisitResult::stack_range(&raw const updated_offset),
                        optional_const_Type_ptr::new_const_Type_ptr_0(VisitResult::type_(&raw const ref_offset))
                    ));
                    {
                        rt::temp!(t_26, VisitResult);
                        rt::temp!(t_25, VisitResult);
                        VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut ref_, {
                            rt::ok!(ImplementationVisitor_StackScope::Yield(t_25.p(), &raw mut scope, {
                                VisitResult::torque_ctor_VisitResult_ref_dcf38(t_26.p(), &raw const ref_);
                                t_26.live()
                            }));
                            t_25.live()
                        })
                    };
                }
                {
                    rt::temp!(t_27, VisitResult);
                    LocationReference::HeapReference(
                        ret,
                        {
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(t_27.p(), &raw const ref_);
                            t_27.live()
                        },
                        field_synchronization::kNone,
                    );
                }
                return;
            }
        }
        let mut object_result = rt::room!(VisitResult);
        rt::ok!(Self::GenerateFetchFromLocation(&raw mut object_result, this, reference));
        let _object_result = rt::guard(&raw mut object_result);
        let mut class_type = Type::ClassSupertype(VisitResult::type_(&raw const object_result));
        if class_type.to_bool() {
            // This is a hack to distinguish the situation where we want to use
            // overloaded field accessors from when we want to create a reference.
            let has_explicit_overloads: bool = {
                rt::temp!(t_29, string);
                rt::temp!(t_28, QualifiedName);
                let mut t_31 = rt::room!([*const Type; 1]);
                rt::temp!(t_30, vector_const_Type_ptr);
                rt::ok!(Self::TestLookupCallable(
                    this,
                    {
                        QualifiedName::ctor(t_28.p(), {
                            op_add_i8_char_traits_i8_allocator_i8(t_29.p(), c".".as_ptr(), fieldname);
                            t_29.live()
                        });
                        t_28.live()
                    },
                    {
                        vector_const_Type_ptr::ctor_initializer_list_const_Type_ptr(
                            t_30.p(),
                            initializer_list_const_Type_ptr {
                                __begin_: {
                                    t_31 = [VisitResult::type_(&raw const object_result)];
                                    &raw const t_31
                                } as *const *const Type,
                                __size_: 1,
                            },
                        );
                        t_30.live()
                    }
                ))
            };
            if rt::ok!(AggregateType::HasField(
                *optional_const_ClassType_ptr::__Cr_op_deref_db4b7(&raw mut class_type) as *const AggregateType,
                fieldname
            )) && !has_explicit_overloads
            {
                let field: *const Field = rt::ok!(AggregateType::LookupField(
                    *optional_const_ClassType_ptr::__Cr_op_deref_db4b7(&raw mut class_type) as *const AggregateType,
                    fieldname
                ));
                if GlobalContext::collect_language_server_data()
                    && __optional_storage_base_SourcePosition::__Cr_has_value_const_139c1(
                        &raw const pos.base.base.base.base.base,
                    )
                {
                    LanguageServerData::AddDefinition(
                        *optional_SourcePosition::__Cr_op_deref_2d8c7(&raw mut pos),
                        (*field).pos,
                    );
                }
                if GlobalContext::collect_kythe_data() {
                    KytheData::AddClassFieldUse(*optional_SourcePosition::__Cr_op_deref_2d8c7(&raw mut pos), field);
                }
                {
                    rt::temp!(t_32, VisitResult);
                    rt::ok!(Self::GenerateFieldReference(
                        ret,
                        this,
                        {
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(t_32.p(), &raw const object_result);
                            t_32.live()
                        },
                        field,
                        *optional_const_ClassType_ptr::__Cr_op_deref_db4b7(&raw mut class_type),
                        false
                    ));
                }
                return;
            }
        }
        {
            rt::temp!(t_33, VisitResult);
            rt::temp!(t_34, string);
            LocationReference::FieldAccess(
                ret,
                {
                    VisitResult::torque_ctor_VisitResult_ref_dcf38(t_33.p(), &raw const object_result);
                    t_33.live()
                },
                {
                    string::__Cr_ctor_string_ref_366d5(t_34.p(), fieldname);
                    t_34.live()
                },
            );
        }
    }

    pub unsafe fn GetLocationReference_ElementAccessExpression_ptr(
        ret: *mut LocationReference,
        this: *mut Self,
        expr: *mut ElementAccessExpression,
    ) {
        rt::large!(reference, LocationReference);
        rt::ok!(Self::GetLocationReference(reference, this, (*expr).array));
        let _reference = rt::guard(reference);
        let mut index = rt::room!(VisitResult);
        rt::ok!(Self::Visit_Expression_ptr(&raw mut index, this, (*expr).index));
        let _index = rt::guard(&raw mut index);
        if LocationReference::IsHeapSlice(reference) {
            {
                rt::large_temp!(t_1, LocationReference);
                rt::temp!(t_2, VisitResult);
                rt::ok!(Self::GenerateReferenceToItemInHeapSlice(
                    ret,
                    this,
                    {
                        LocationReference::torque_ctor_LocationReference_ref_27d21(t_1.p(), reference);
                        t_1.live()
                    },
                    {
                        VisitResult::torque_ctor_VisitResult_ref_dcf38(t_2.p(), &raw const index);
                        t_2.live()
                    }
                ));
            }
        } else {
            {
                rt::temp!(t_3, VisitResult);
                rt::temp!(t_4, VisitResult);
                LocationReference::ArrayAccess(
                    ret,
                    {
                        rt::ok!(Self::GenerateFetchFromLocation(t_3.p(), this, reference));
                        t_3.live()
                    },
                    {
                        VisitResult::torque_ctor_VisitResult_ref_dcf38(t_4.p(), &raw const index);
                        t_4.live()
                    },
                );
            }
        }
    }

    pub unsafe fn GenerateReferenceToItemInHeapSlice(
        ret: *mut LocationReference,
        this: *mut Self,
        slice: *mut LocationReference,
        index: *mut VisitResult,
    ) {
        let mut arguments = rt::room!(Arguments);
        {
            rt::temp!(t_1, [VisitResult; 1]);
            {
                VisitResultVector::ctor_initializer_list_VisitResult(
                    &raw mut arguments.parameters,
                    initializer_list_VisitResult {
                        __begin_: {
                            let a_2 = t_1.p() as *mut VisitResult;
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(a_2, index);
                            t_1.live()
                        } as *const VisitResult,
                        __size_: 1,
                    },
                );
                arguments.labels = vector_Binding_LocalLabel_ptr::new();
            }
        }
        let _arguments = rt::guard(&raw mut arguments);
        let slice_type = *optional_const_StructType_ptr::__Cr_op_deref_44bd5(&mut Type::StructSupertype(
            VisitResult::type_(LocationReference::heap_slice(slice)),
        ));
        let method: *mut Method = {
            rt::temp!(t_3, string);
            rt::temp!(t_4, vector_const_Type_ptr);
            rt::ok!(Self::LookupMethod(
                this,
                {
                    string::ctor_0(t_3.p(), c"AtIndex".as_ptr(), rt::zeroed!(allocator_i8));
                    t_3.live()
                },
                slice_type as *const AggregateType,
                &raw const arguments,
                {
                    *t_4.p() = vector_const_Type_ptr::new();
                    t_4.live()
                }
            ))
        };
        // The reference has to be treated like a normal value when calling methods
        // on the underlying slice implementation.
        rt::large!(slice_value, LocationReference);
        {
            rt::temp!(t_5, VisitResult);
            rt::temp!(t_6, string);
            LocationReference::Temporary(
                slice_value,
                {
                    VisitResult::torque_ctor_VisitResult_ref_dcf38(t_5.p(), LocationReference::GetVisitResult(slice));
                    t_5.live()
                },
                {
                    string::ctor_0(t_6.p(), c"slice as value".as_ptr(), rt::zeroed!(allocator_i8));
                    t_6.live()
                },
            );
        }
        let _slice_value = rt::guard(slice_value);
        {
            rt::large_temp!(t_8, optional_LocationReference);
            rt::temp!(t_9, Arguments);
            rt::temp!(t_10, vector_const_Type_ptr);
            rt::temp!(t_7, VisitResult);
            LocationReference::HeapReference(
                ret,
                {
                    rt::ok!(Self::GenerateCall_Callable_ptr(
                        t_7.p(),
                        this,
                        method as *mut Callable,
                        {
                            optional_LocationReference::ctor_LocationReference_0(t_8.p(), slice_value);
                            t_8.live()
                        },
                        {
                            Arguments::ctor(t_9.p(), &raw const arguments);
                            t_9.live()
                        },
                        {
                            *t_10.p() = vector_const_Type_ptr::new();
                            t_10.live()
                        },
                        false
                    ));
                    t_7.live()
                },
                field_synchronization::kNone,
            );
        }
    }

    pub unsafe fn GetLocationReference_IdentifierExpression_ptr(
        ret: *mut LocationReference,
        this: *mut Self,
        expr: *mut IdentifierExpression,
    ) {
        if vector_string::__Cr_empty_const_5d452(&raw const (*expr).namespace_qualification) {
            let mut value = rt::ok!(Self::TryLookupLocalValue(this, &raw const (*(*expr).name).value));
            if value.to_bool() {
                if GlobalContext::collect_language_server_data() {
                    LanguageServerData::AddDefinition(
                        (*(*expr).name).base.pos,
                        Binding_LocalValue::declaration_position(
                            *optional_Binding_LocalValue_ptr::__Cr_op_deref_42cbc(&raw mut value),
                        ),
                    );
                }
                if GlobalContext::collect_kythe_data() {
                    if !IdentifierExpression::IsThis(expr) {
                        KytheData::AddBindingUse_Binding_LocalValue_ptr(
                            (*(*expr).name).base.pos,
                            *optional_Binding_LocalValue_ptr::__Cr_op_deref_42cbc(&raw mut value),
                        );
                    }
                }
                if !vector_TypeExpression_ptr::empty(&raw const (*expr).generic_arguments) {
                    {
                        ReportError_i8_array_ref_Identifier_ptr_ref(
                            c"cannot have generic parameters on local name ".as_ptr() as *const [i8; 46],
                            &raw mut (*expr).name,
                        );
                        return rt::nothing();
                    };
                }
                rt::ok!(LocalValue::GetLocationReference(
                    ret,
                    *optional_Binding_LocalValue_ptr::__Cr_op_deref_42cbc(&raw mut value) as *mut LocalValue,
                    *optional_Binding_LocalValue_ptr::__Cr_op_deref_42cbc(&raw mut value)
                ));
                return;
            }
        }
        if IdentifierExpression::IsThis(expr) {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_c1b5f(
                    c"\"this\" cannot be qualified".as_ptr() as *const [i8; 27]
                );
                return rt::nothing();
            };
        }
        let mut name = rt::room!(QualifiedName);
        {
            rt::temp!(t_1, vector_string);
            rt::temp!(t_2, string);
            QualifiedName::ctor_vector_string(
                &raw mut name,
                {
                    vector_string::__Cr_ctor_vector_string_ref_d842b(
                        t_1.p(),
                        &raw const (*expr).namespace_qualification,
                    );
                    t_1.live()
                },
                {
                    string::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const (*(*expr).name).value);
                    t_2.live()
                },
            );
        }
        let _name = rt::guard(&raw mut name);
        let mut builtin = rt::ok!(Declarations::TryLookupBuiltin(&raw const name));
        if builtin.to_bool() {
            if GlobalContext::collect_language_server_data() {
                LanguageServerData::AddDefinition(
                    (*(*expr).name).base.pos,
                    Declarable::Position(*optional_Builtin_ptr::op_deref(&raw mut builtin) as *const Declarable),
                );
            }
            // TODO(v8:12261): Consider collecting KytheData here.
            {
                rt::temp!(t_3, VisitResult);
                rt::temp!(t_4, string);
                LocationReference::Temporary(
                    ret,
                    {
                        rt::ok!(Self::GetBuiltinCode(t_3.p(), this, *optional_Builtin_ptr::op_deref(&raw mut builtin)));
                        t_3.live()
                    },
                    {
                        op_add_i8_char_traits_i8_allocator_i8(
                            t_4.p(),
                            c"builtin ".as_ptr(),
                            &raw const (*(*expr).name).value,
                        );
                        t_4.live()
                    },
                );
            }
            return;
        }
        if !vector_TypeExpression_ptr::empty(&raw const (*expr).generic_arguments) {
            let generic = rt::ok!(Declarations::LookupUniqueGeneric(&raw const name));
            let specialization: *mut Callable = {
                rt::temp!(t_5, SpecializationKey_GenericCallable);
                rt::ok!(GetOrCreateSpecialization({
                    let v_6 = t_5.p();
                    (*v_6).generic = generic;
                    rt::ok!(TypeVisitor::ComputeTypeVector(
                        &raw mut (*v_6).specialized_types,
                        &raw const (*expr).generic_arguments
                    ));
                    t_5.live()
                }))
            };
            let mut builtin = Builtin::DynamicCast(specialization as *mut Declarable);
            if !builtin.is_null() {
                {
                    rt::temp!(t_7, VisitResult);
                    rt::temp!(t_8, string);
                    LocationReference::Temporary(
                        ret,
                        {
                            rt::ok!(Self::GetBuiltinCode(t_7.p(), this, builtin));
                            t_7.live()
                        },
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_8.p(),
                                c"builtin ".as_ptr(),
                                &raw const (*(*expr).name).value,
                            );
                            t_8.live()
                        },
                    );
                }
                return;
            } else {
                {
                    torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_8011b(
                        c"cannot create function pointer for non-builtin ".as_ptr() as *const [i8; 48],
                        GenericDeclarable_Callable_ptr_6e9c::name(
                            generic as *const GenericDeclarable_Callable_ptr_6e9c,
                        ),
                    );
                    return rt::nothing();
                };
            }
        }
        let mut value = rt::ok!(Declarations::LookupValue(&raw const name));
        rt::check!(
            Declarable::Position(value as *const Declarable).source.IsValid(),
            V8_Fatal,
            c"value->Position().source.IsValid()"
        );
        let stream = *ContextualVariable_5d6f::Get();
        if !stream.is_null() {
            set_SourceId::__Cr_insert_SourceId_ref_42a83(
                &raw mut (*stream).required_builtin_includes,
                &mut Declarable::Position(value as *const Declarable).source,
            );
        }
        if GlobalContext::collect_language_server_data() {
            LanguageServerData::AddDefinition((*(*expr).name).base.pos, (*Value::name(value)).base.pos);
        }
        let constant = NamespaceConstant::DynamicCast(value as *mut Declarable);
        if !constant.is_null() {
            if GlobalContext::collect_kythe_data() {
                KytheData::AddConstantUse((*(*expr).name).base.pos, constant as *const Value);
            }
            let this_9 = Value::type_(constant as *const Value);
            if ((**(this_9 as *const *const Type_vtable)).IsConstexpr)(this_9) {
                {
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, VisitResult);
                    rt::temp!(t_12, string);
                    LocationReference::Temporary(
                        ret,
                        {
                            VisitResult::ctor_Type_ptr_string_ref(t_10.p(), Value::type_(constant as *const Value), {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                    t_11.p(),
                                    NamespaceConstant::external_name(constant),
                                    c"(state_)".as_ptr(),
                                );
                                t_11.live()
                            });
                            t_10.live()
                        },
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_12.p(),
                                c"namespace constant ".as_ptr(),
                                &raw const (*(*expr).name).value,
                            );
                            t_12.live()
                        },
                    );
                }
                return;
            }
            rt::ok!(CfgAssembler::Emit(
                Self::assembler(this),
                &mut rt::scoped(Instruction::new_NamespaceConstantInstruction(
                    &mut rt::scoped(NamespaceConstantInstruction::new(constant)).0
                ))
                .0
            ));
            let stack_range = CfgAssembler::TopRange(
                Self::assembler(this),
                rt::ok!(LoweredSlotCount(Value::type_(constant as *const Value))),
            );
            {
                rt::temp!(t_13, VisitResult);
                rt::temp!(t_14, string);
                LocationReference::Temporary(
                    ret,
                    {
                        VisitResult::ctor_Type_ptr_StackRange(
                            t_13.p(),
                            Value::type_(constant as *const Value),
                            stack_range,
                        );
                        t_13.live()
                    },
                    {
                        op_add_i8_char_traits_i8_allocator_i8(
                            t_14.p(),
                            c"namespace constant ".as_ptr(),
                            &raw const (*(*expr).name).value,
                        );
                        t_14.live()
                    },
                );
            }
            return;
        }
        let constant = ExternConstant::cast(value as *mut Declarable);
        if GlobalContext::collect_kythe_data() {
            KytheData::AddConstantUse((*(*expr).name).base.pos, constant as *const Value);
        }
        {
            rt::temp!(t_16, VisitResult);
            rt::temp!(t_17, VisitResult);
            rt::temp!(t_15, VisitResult);
            rt::temp!(t_18, string);
            LocationReference::Temporary(
                ret,
                {
                    rt::ok!(CppConstant(
                        t_15.p(),
                        VisitResult::type_({
                            Value::value(t_16.p(), constant as *const Value);
                            t_16.live()
                        }),
                        VisitResult::constexpr_value({
                            Value::value(t_17.p(), constant as *const Value);
                            t_17.live()
                        })
                    ));
                    t_15.live()
                },
                {
                    op_add_i8_char_traits_i8_allocator_i8(
                        t_18.p(),
                        c"extern value ".as_ptr(),
                        &raw const (*(*expr).name).value,
                    );
                    t_18.live()
                },
            );
        }
    }

    pub unsafe fn GetLocationReference_DereferenceExpression_ptr(
        ret: *mut LocationReference,
        this: *mut Self,
        expr: *mut DereferenceExpression,
    ) {
        let mut ref_ = rt::room!(VisitResult);
        rt::ok!(Self::Visit_Expression_ptr(&raw mut ref_, this, (*expr).reference));
        let _ref = rt::guard(&raw mut ref_);
        if !rt::ok!(TypeOracle::MatchReferenceGeneric(
            VisitResult::type_(&raw const ref_),
            std::ptr::null_mut::<bool>()
        ))
        .to_bool()
        {
            {
                rt::temp!(t_1, MessageBuilder);
                {
                    MessageBuilder::Throw({
                        rt::ok!(torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_27a71(
                            t_1.p(),
                            c"Operator * expects a reference type but found a value of type ".as_ptr()
                                as *const [i8; 63],
                            VisitResult::type_(&raw const ref_)
                        ));
                        t_1.live()
                    });
                    return rt::nothing();
                }
            }
        }
        {
            rt::temp!(t_2, VisitResult);
            LocationReference::HeapReference(
                ret,
                {
                    VisitResult::torque_ctor_VisitResult_ref_dcf38(t_2.p(), &raw const ref_);
                    t_2.live()
                },
                field_synchronization::kNone,
            );
        }
    }

    pub unsafe fn GenerateFetchFromLocation(
        ret: *mut VisitResult,
        this: *mut Self,
        reference: *const LocationReference,
    ) {
        if LocationReference::IsTemporary(reference) {
            rt::ok!(Self::GenerateCopy(ret, this, LocationReference::temporary(reference)));
        } else if LocationReference::IsVariableAccess(reference) {
            rt::ok!(Self::GenerateCopy(ret, this, LocationReference::variable(reference)));
            return;
        } else if LocationReference::IsHeapReference(reference) {
            let referenced_type = *optional_const_Type_ptr::__Cr_op_deref_29aad(&mut rt::ok!(
                LocationReference::ReferencedType(reference)
            ));
            if referenced_type == rt::ok!(TypeOracle::GetFloat64OrUndefinedOrHoleType()) {
                {
                    rt::temp!(t_3, [string; 1]);
                    rt::temp!(t_2, vector_string);
                    rt::temp!(t_5, string);
                    rt::temp!(t_1, QualifiedName);
                    rt::temp!(t_8, [VisitResult; 1]);
                    rt::temp!(t_6, Arguments);
                    rt::temp!(t_10, vector_const_Type_ptr);
                    rt::ok!(Self::GenerateCall_QualifiedName_ref(
                        ret,
                        this,
                        {
                            QualifiedName::ctor_vector_string(
                                t_1.p(),
                                {
                                    vector_string::__Cr_ctor_initializer_list_string_bb016(
                                        t_2.p(),
                                        initializer_list_string {
                                            __begin_: {
                                                let a_4 = t_3.p() as *mut string;
                                                string::ctor_0(
                                                    a_4,
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator_i8),
                                                );
                                                t_3.live()
                                            } as *const string,
                                            __size_: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                {
                                    string::ctor_0(
                                        t_5.p(),
                                        c"LoadFloat64OrUndefinedOrHole".as_ptr(),
                                        rt::zeroed!(allocator_i8),
                                    );
                                    t_5.live()
                                },
                            );
                            t_1.live()
                        },
                        {
                            {
                                let v_7 = t_6.p();
                                VisitResultVector::ctor_initializer_list_VisitResult(
                                    &raw mut (*v_7).parameters,
                                    initializer_list_VisitResult {
                                        __begin_: {
                                            let a_9 = t_8.p() as *mut VisitResult;
                                            VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                                a_9,
                                                LocationReference::heap_reference(reference),
                                            );
                                            t_8.live()
                                        } as *const VisitResult,
                                        __size_: 1,
                                    },
                                );
                                (*v_7).labels = vector_Binding_LocalLabel_ptr::new();
                            }
                            t_6.live()
                        },
                        {
                            *t_10.p() = vector_const_Type_ptr::new();
                            t_10.live()
                        },
                        false
                    ));
                }
                return;
            } else {
                let mut struct_type = Type::StructSupertype(referenced_type);
                if struct_type.to_bool() {
                    let mut result_range = CfgAssembler::TopRange(Self::assembler(this), 0);
                    let range_1: *const vector_Field = rt::ok!(AggregateType::fields(
                        *optional_const_StructType_ptr::__Cr_op_deref_6ef23(&raw mut struct_type)
                            as *const AggregateType
                    ));
                    for field in
                        rt::each(vector_Field::begin_const(range_1).__i_, vector_Field::end_const(range_1).__i_)
                    {
                        let mut scope = ImplementationVisitor_StackScope::new(this);
                        let _scope = rt::guard(&raw mut scope);
                        let fieldname: *const string = &raw const (*field).name_and_type.name;
                        let mut field_value = rt::room!(VisitResult);
                        {
                            rt::large_temp!(t_13, LocationReference);
                            rt::large_temp!(t_12, LocationReference);
                            rt::temp!(t_11, VisitResult);
                            rt::ok!(ImplementationVisitor_StackScope::Yield(&raw mut field_value, &raw mut scope, {
                                rt::ok!(Self::GenerateFetchFromLocation(t_11.p(), this, {
                                    rt::ok!(Self::GenerateFieldAccess(
                                        t_12.p(),
                                        this,
                                        {
                                            LocationReference::torque_ctor_LocationReference_ref_27d21(
                                                t_13.p(),
                                                reference,
                                            );
                                            t_13.live()
                                        },
                                        fieldname,
                                        false,
                                        optional_SourcePosition::new()
                                    ));
                                    t_12.live()
                                }));
                                t_11.live()
                            }));
                        }
                        let _field_value = rt::guard(&raw mut field_value);
                        StackRange::Extend(&raw mut result_range, *VisitResult::stack_range(&raw const field_value));
                    }
                    VisitResult::ctor_Type_ptr_StackRange(ret, referenced_type, result_range);
                    return;
                } else {
                    {
                        rt::temp!(t_14, VisitResult);
                        rt::ok!(Self::GenerateCopy(t_14.p(), this, LocationReference::heap_reference(reference)));
                        t_14.live()
                    };
                    let sync = LocationReference::heap_reference_synchronization(reference);
                    rt::ok!(CfgAssembler::Emit(
                        Self::assembler(this),
                        &mut rt::scoped(Instruction::new_LoadReferenceInstruction(
                            &mut rt::scoped(LoadReferenceInstruction::new_Type_ptr(referenced_type, sync)).0
                        ))
                        .0
                    ));
                    VisitResult::ctor_Type_ptr_StackRange(
                        ret,
                        referenced_type,
                        CfgAssembler::TopRange(Self::assembler(this), 1),
                    );
                    return;
                }
            }
        } else if LocationReference::IsBitFieldAccess(reference) {
            // First fetch the bitfield struct, then get the bits out of it.
            let mut bit_field_struct = rt::room!(VisitResult);
            rt::ok!(Self::GenerateFetchFromLocation(
                &raw mut bit_field_struct,
                this,
                LocationReference::bit_field_struct_location(reference)
            ));
            let _bit_field_struct = rt::guard(&raw mut bit_field_struct);
            {
                rt::temp!(t_16, BitField);
                rt::temp!(t_15, LoadBitFieldInstruction);
                rt::temp!(t_17, Instruction);
                rt::ok!(CfgAssembler::Emit(Self::assembler(this), {
                    *t_17.p() = Instruction::new_LoadBitFieldInstruction({
                        LoadBitFieldInstruction::ctor_Type_ptr(
                            t_15.p(),
                            VisitResult::type_(&raw const bit_field_struct),
                            {
                                BitField::torque_ctor_BitField_ref_107a4(
                                    t_16.p(),
                                    LocationReference::bit_field(reference),
                                );
                                t_16.live()
                            },
                        );
                        t_15.live()
                    });
                    t_17.live()
                }));
            }
            VisitResult::ctor_Type_ptr_StackRange(
                ret,
                *optional_const_Type_ptr::__Cr_op_deref_29aad(&mut rt::ok!(LocationReference::ReferencedType(
                    reference
                ))),
                CfgAssembler::TopRange(Self::assembler(this), 1),
            );
            return;
        } else {
            if LocationReference::IsHeapSlice(reference) {
                {
                    torque_ReportError_i8_array_ref_i8_array_ref_95_c2b4e(
                        c"fetching a value directly from an indexed field isn't allowed".as_ptr() as *const [i8; 62],
                    );
                    return rt::nothing();
                };
            }
            {
                rt::temp!(t_18, string);
                rt::temp!(t_19, Arguments);
                rt::temp!(t_21, vector_const_Type_ptr);
                rt::ok!(Self::GenerateCall(
                    ret,
                    this,
                    {
                        string::__Cr_ctor_string_ref_366d5(t_18.p(), LocationReference::eval_function(reference));
                        t_18.live()
                    },
                    {
                        {
                            let v_20 = t_19.p();
                            VisitResultVector::ctor(
                                &raw mut (*v_20).parameters,
                                LocationReference::call_arguments(reference),
                            );
                            (*v_20).labels = vector_Binding_LocalLabel_ptr::new();
                        }
                        t_19.live()
                    },
                    {
                        *t_21.p() = vector_const_Type_ptr::new();
                        t_21.live()
                    },
                    false
                ));
            }
            return;
        }
    }

    pub unsafe fn GenerateAssignToLocation(
        this: *mut Self,
        reference: *const LocationReference,
        assignment_value: *const VisitResult,
    ) {
        if LocationReference::IsCallAccess(reference) {
            let mut arguments = rt::room!(Arguments);
            {
                VisitResultVector::ctor(&raw mut arguments.parameters, LocationReference::call_arguments(reference));
                arguments.labels = vector_Binding_LocalLabel_ptr::new();
            }
            let _arguments = rt::guard(&raw mut arguments);
            vector_VisitResult::__Cr_push_back_VisitResult_ref_b85de(
                &raw mut arguments.parameters.base,
                assignment_value,
            );
            {
                rt::temp!(t_2, string);
                rt::temp!(t_3, Arguments);
                rt::temp!(t_4, vector_const_Type_ptr);
                rt::temp!(t_1, VisitResult);
                rt::ok!(Self::GenerateCall(
                    t_1.p(),
                    this,
                    {
                        string::__Cr_ctor_string_ref_366d5(t_2.p(), LocationReference::assign_function(reference));
                        t_2.live()
                    },
                    {
                        Arguments::ctor(t_3.p(), &raw const arguments);
                        t_3.live()
                    },
                    {
                        *t_4.p() = vector_const_Type_ptr::new();
                        t_4.live()
                    },
                    false
                ));
                t_1.live()
            };
        } else if LocationReference::IsVariableAccess(reference) {
            let mut variable = rt::room!(VisitResult);
            VisitResult::torque_ctor_VisitResult_ref_dcf38(&raw mut variable, LocationReference::variable(reference));
            let _variable = rt::guard(&raw mut variable);
            let mut converted_value = rt::room!(VisitResult);
            {
                rt::temp!(t_5, VisitResult);
                rt::ok!(Self::GenerateImplicitConvert(
                    &raw mut converted_value,
                    this,
                    VisitResult::type_(&raw const variable),
                    {
                        VisitResult::torque_ctor_VisitResult_ref_dcf38(t_5.p(), assignment_value);
                        t_5.live()
                    }
                ));
            }
            let _converted_value = rt::guard(&raw mut converted_value);
            rt::ok!(CfgAssembler::Poke(
                Self::assembler(this),
                *VisitResult::stack_range(&raw const variable),
                *VisitResult::stack_range(&raw const converted_value),
                optional_const_Type_ptr::new_const_Type_ptr_0(VisitResult::type_(&raw const variable))
            ));
            // Local variables are detected by the existence of a binding. Assignment
            // to local variables is recorded to support lint errors.
            if LocationReference::binding(reference).to_bool() {
                Binding_LocalValue::SetWritten(*optional_Binding_LocalValue_ptr::__Cr_op_deref_183cd(
                    &mut LocationReference::binding(reference),
                ));
            }
        } else if LocationReference::IsHeapSlice(reference) {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_d3c89(
                    c"assigning a value directly to an indexed field isn't allowed".as_ptr() as *const [i8; 61],
                );
                return rt::nothing();
            };
        } else if LocationReference::IsHeapReference(reference) {
            let referenced_type = *optional_const_Type_ptr::__Cr_op_deref_29aad(&mut rt::ok!(
                LocationReference::ReferencedType(reference)
            ));
            if rt::ok!(LocationReference::IsConst(reference)) {
                {
                    rt::temp!(t_6, MessageBuilder);
                    {
                        MessageBuilder::Throw({
                            rt::ok!(torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_8a6f8(
                                t_6.p(),
                                c"cannot assign to const value of type ".as_ptr() as *const [i8; 38],
                                referenced_type
                            ));
                            t_6.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            if referenced_type == rt::ok!(TypeOracle::GetFloat64OrUndefinedOrHoleType()) {
                {
                    rt::temp!(t_10, [string; 1]);
                    rt::temp!(t_9, vector_string);
                    rt::temp!(t_12, string);
                    rt::temp!(t_8, QualifiedName);
                    rt::temp!(t_15, [VisitResult; 2]);
                    rt::temp!(t_13, Arguments);
                    rt::temp!(t_17, vector_const_Type_ptr);
                    rt::temp!(t_7, VisitResult);
                    rt::ok!(Self::GenerateCall_QualifiedName_ref(
                        t_7.p(),
                        this,
                        {
                            QualifiedName::ctor_vector_string(
                                t_8.p(),
                                {
                                    vector_string::__Cr_ctor_initializer_list_string_bb016(
                                        t_9.p(),
                                        initializer_list_string {
                                            __begin_: {
                                                let a_11 = t_10.p() as *mut string;
                                                string::ctor_0(
                                                    a_11,
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator_i8),
                                                );
                                                t_10.live()
                                            } as *const string,
                                            __size_: 1,
                                        },
                                    );
                                    t_9.live()
                                },
                                {
                                    string::ctor_0(
                                        t_12.p(),
                                        c"StoreFloat64OrUndefinedOrHole".as_ptr(),
                                        rt::zeroed!(allocator_i8),
                                    );
                                    t_12.live()
                                },
                            );
                            t_8.live()
                        },
                        {
                            {
                                let v_14 = t_13.p();
                                VisitResultVector::ctor_initializer_list_VisitResult(
                                    &raw mut (*v_14).parameters,
                                    initializer_list_VisitResult {
                                        __begin_: {
                                            {
                                                let a_16 = t_15.p() as *mut VisitResult;
                                                VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                                    a_16,
                                                    LocationReference::heap_reference(reference),
                                                );
                                                VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                                    a_16.add(1),
                                                    assignment_value,
                                                );
                                            }
                                            t_15.live()
                                        } as *const VisitResult,
                                        __size_: 2,
                                    },
                                );
                                (*v_14).labels = vector_Binding_LocalLabel_ptr::new();
                            }
                            t_13.live()
                        },
                        {
                            *t_17.p() = vector_const_Type_ptr::new();
                            t_17.live()
                        },
                        false
                    ));
                    t_7.live()
                };
            } else {
                let mut struct_type = Type::StructSupertype(referenced_type);
                if struct_type.to_bool() {
                    let this_18 = VisitResult::type_(assignment_value);
                    if !((**(this_18 as *const *const Type_vtable)).IsSubtypeOf)(this_18, referenced_type) {
                        {
                            ReportError_i8_array_ref_8738(
                                c"Cannot assign to ".as_ptr() as *const [i8; 18],
                                referenced_type,
                                c" with value of type ".as_ptr() as *const [i8; 21],
                                VisitResult::type_(assignment_value),
                            );
                            return rt::nothing();
                        };
                    }
                    let range_1: *const vector_Field = rt::ok!(AggregateType::fields(
                        *optional_const_StructType_ptr::__Cr_op_deref_6ef23(&raw mut struct_type)
                            as *const AggregateType
                    ));
                    for field in
                        rt::each(vector_Field::begin_const(range_1).__i_, vector_Field::end_const(range_1).__i_)
                    {
                        let fieldname: *const string = &raw const (*field).name_and_type.name;
                        // Allow assignment of structs even if they contain const fields.
                        // Const on struct fields just disallows direct writes to them.
                        let ignore_stuct_field_constness: bool = true;
                        {
                            rt::large_temp!(t_20, LocationReference);
                            rt::large_temp!(t_19, LocationReference);
                            rt::temp!(t_22, VisitResult);
                            rt::temp!(t_21, VisitResult);
                            rt::ok!(Self::GenerateAssignToLocation(
                                this,
                                {
                                    rt::ok!(Self::GenerateFieldAccess(
                                        t_19.p(),
                                        this,
                                        {
                                            LocationReference::torque_ctor_LocationReference_ref_27d21(
                                                t_20.p(),
                                                reference,
                                            );
                                            t_20.live()
                                        },
                                        fieldname,
                                        ignore_stuct_field_constness,
                                        optional_SourcePosition::new()
                                    ));
                                    t_19.live()
                                },
                                {
                                    rt::ok!(ProjectStructField(
                                        t_21.p(),
                                        {
                                            VisitResult::torque_ctor_VisitResult_ref_dcf38(t_22.p(), assignment_value);
                                            t_22.live()
                                        },
                                        fieldname
                                    ));
                                    t_21.live()
                                }
                            ));
                        }
                    }
                } else {
                    {
                        rt::temp!(t_23, VisitResult);
                        rt::ok!(Self::GenerateCopy(t_23.p(), this, LocationReference::heap_reference(reference)));
                        t_23.live()
                    };
                    let mut converted_assignment_value = rt::room!(VisitResult);
                    {
                        rt::temp!(t_24, VisitResult);
                        rt::ok!(Self::GenerateImplicitConvert(
                            &raw mut converted_assignment_value,
                            this,
                            referenced_type,
                            {
                                VisitResult::torque_ctor_VisitResult_ref_dcf38(t_24.p(), assignment_value);
                                t_24.live()
                            }
                        ));
                    }
                    let _converted_assignment_value = rt::guard(&raw mut converted_assignment_value);
                    if referenced_type == rt::ok!(TypeOracle::GetFloat64Type()) {
                        let mut silenced_float_value = rt::room!(VisitResult);
                        {
                            rt::temp!(t_25, string);
                            rt::temp!(t_28, [VisitResult; 1]);
                            rt::temp!(t_26, Arguments);
                            rt::temp!(t_30, vector_const_Type_ptr);
                            rt::ok!(Self::GenerateCall(
                                &raw mut silenced_float_value,
                                this,
                                {
                                    string::ctor_0(t_25.p(), c"Float64SilenceNaN".as_ptr(), rt::zeroed!(allocator_i8));
                                    t_25.live()
                                },
                                {
                                    {
                                        let v_27 = t_26.p();
                                        VisitResultVector::ctor_initializer_list_VisitResult(
                                            &raw mut (*v_27).parameters,
                                            initializer_list_VisitResult {
                                                __begin_: {
                                                    let a_29 = t_28.p() as *mut VisitResult;
                                                    VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                                        a_29,
                                                        assignment_value,
                                                    );
                                                    t_28.live()
                                                }
                                                    as *const VisitResult,
                                                __size_: 1,
                                            },
                                        );
                                        (*v_27).labels = vector_Binding_LocalLabel_ptr::new();
                                    }
                                    t_26.live()
                                },
                                {
                                    *t_30.p() = vector_const_Type_ptr::new();
                                    t_30.live()
                                },
                                false
                            ));
                        }
                        let _silenced_float_value = rt::guard(&raw mut silenced_float_value);
                        rt::ok!(CfgAssembler::Poke(
                            Self::assembler(this),
                            *VisitResult::stack_range(&raw const converted_assignment_value),
                            *VisitResult::stack_range(&raw const silenced_float_value),
                            optional_const_Type_ptr::__Cr_new_Type_ptr_ref_0_Type_ptr_ref_389_13103(referenced_type)
                        ));
                    }
                    rt::ok!(CfgAssembler::Emit(
                        Self::assembler(this),
                        &mut rt::scoped(Instruction::new_StoreReferenceInstruction(
                            &mut rt::scoped(StoreReferenceInstruction::new(referenced_type)).0
                        ))
                        .0
                    ));
                }
            }
        } else if LocationReference::IsBitFieldAccess(reference) {
            // First fetch the bitfield struct, then set the updated bits, then store
            // it back to where we found it.
            let mut bit_field_struct = rt::room!(VisitResult);
            rt::ok!(Self::GenerateFetchFromLocation(
                &raw mut bit_field_struct,
                this,
                LocationReference::bit_field_struct_location(reference)
            ));
            let _bit_field_struct = rt::guard(&raw mut bit_field_struct);
            let mut converted_value = rt::room!(VisitResult);
            {
                rt::temp!(t_31, VisitResult);
                rt::ok!(Self::GenerateImplicitConvert(
                    &raw mut converted_value,
                    this,
                    *optional_const_Type_ptr::__Cr_op_deref_29aad(&mut rt::ok!(LocationReference::ReferencedType(
                        reference
                    ))),
                    {
                        VisitResult::torque_ctor_VisitResult_ref_dcf38(t_31.p(), assignment_value);
                        t_31.live()
                    }
                ));
            }
            let _converted_value_2 = rt::guard(&raw mut converted_value);
            let mut updated_bit_field_struct = rt::room!(VisitResult);
            {
                rt::temp!(t_32, VisitResult);
                rt::temp!(t_33, VisitResult);
                rt::ok!(Self::GenerateSetBitField(
                    &raw mut updated_bit_field_struct,
                    this,
                    VisitResult::type_(&raw const bit_field_struct),
                    LocationReference::bit_field(reference),
                    {
                        VisitResult::torque_ctor_VisitResult_ref_dcf38(t_32.p(), &raw const bit_field_struct);
                        t_32.live()
                    },
                    {
                        VisitResult::torque_ctor_VisitResult_ref_dcf38(t_33.p(), &raw const converted_value);
                        t_33.live()
                    },
                    false
                ));
            }
            let _updated_bit_field_struct = rt::guard(&raw mut updated_bit_field_struct);
            rt::ok!(Self::GenerateAssignToLocation(
                this,
                LocationReference::bit_field_struct_location(reference),
                &raw const updated_bit_field_struct
            ));
        } else {
            {
                torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_95160(
                    c"cannot assign to const-bound or temporary ".as_ptr() as *const [i8; 43],
                    LocationReference::temporary_description(reference),
                );
                return rt::nothing();
            };
        }
    }

    pub unsafe fn GeneratePointerCall(
        ret: *mut VisitResult,
        this: *mut Self,
        callee: *mut Expression,
        arguments: *const Arguments,
        is_tailcall: bool,
    ) {
        let mut scope = ImplementationVisitor_StackScope::new(this);
        let _scope = rt::guard(&raw mut scope);
        let mut parameter_types = rt::room!(vector_const_Type_ptr);
        VisitResultVector::ComputeTypeVector(&raw mut parameter_types, &raw const (*arguments).parameters);
        let _parameter_types = rt::guard(&raw mut parameter_types);
        let mut callee_result = rt::room!(VisitResult);
        rt::ok!(Self::Visit_Expression_ptr(&raw mut callee_result, this, callee));
        let _callee_result = rt::guard(&raw mut callee_result);
        if !TypeBase::IsBuiltinPointerType(VisitResult::type_(&raw const callee_result) as *const TypeBase) {
            rt::large!(stream, stringstream);
            stringstream::ctor(stream);
            let _stream = rt::guard(stream);
            rt::ok!(op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    (stream as *mut u8).add(16) as *mut ostream,
                    c"Expected a function pointer type but found ".as_ptr()
                ),
                VisitResult::type_(&raw const callee_result)
            ));
            {
                rt::temp!(t_1, string);
                {
                    ReportError_string({
                        stringstream::str__const(t_1.p(), stream);
                        t_1.live()
                    });
                    return rt::nothing();
                }
            }
        }
        let type_ = BuiltinPointerType::cast(VisitResult::type_(&raw const callee_result) as *const TypeBase);
        if vector_const_Type_ptr::size(BuiltinPointerType::parameter_types(type_))
            != vector_const_Type_ptr::size(&raw const parameter_types)
        {
            rt::large!(stream, stringstream);
            stringstream::ctor(stream);
            let _stream_2 = rt::guard(stream);
            {
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                rt::ok!(op_shl(
                                    op_shl_char_traits_i8_i8_ptr(
                                        (stream as *mut u8).add(16) as *mut ostream,
                                        c"parameter count mismatch calling function pointer with Type: ".as_ptr()
                                    ),
                                    type_ as *const Type
                                )),
                                c" - expected ".as_ptr(),
                            ),
                            {
                                to_string_usize(
                                    t_2.p(),
                                    vector_const_Type_ptr::size(BuiltinPointerType::parameter_types(type_)),
                                );
                                t_2.live()
                            },
                        ),
                        c", found ".as_ptr(),
                    ),
                    {
                        to_string_usize(t_3.p(), vector_const_Type_ptr::size(&raw const parameter_types));
                        t_3.live()
                    },
                )
            };
            {
                rt::temp!(t_4, string);
                {
                    ReportError_string({
                        stringstream::str__const(t_4.p(), stream);
                        t_4.live()
                    });
                    return rt::nothing();
                }
            }
        }
        let mut types = rt::room!(ParameterTypes);
        vector_const_Type_ptr::ctor_vector_const_Type_ptr_ref(
            &raw mut types.types,
            BuiltinPointerType::parameter_types(type_),
        );
        types.var_args = false;
        let _types = rt::guard(&raw mut types);
        rt::large!(sig, Signature);
        Signature::ctor(sig);
        let _sig = rt::guard(sig);
        ParameterTypes::op_assign(&raw mut (*sig).parameter_types, &raw const types);
        if !rt::ok!(IsCompatibleSignature(sig, &raw const parameter_types, 0)) {
            rt::large!(stream, stringstream);
            stringstream::ctor(stream);
            let _stream_3 = rt::guard(stream);
            op_shl_char_traits_i8_i8_ptr(
                rt::ok!(op_shl_vector_const_Type_ptr_ref(
                    op_shl_char_traits_i8_i8_ptr(
                        rt::ok!(op_shl_vector_const_Type_ptr_ref(
                            op_shl_char_traits_i8_i8_ptr(
                                (stream as *mut u8).add(16) as *mut ostream,
                                c"parameters do not match function pointer signature. Expected: (".as_ptr()
                            ),
                            BuiltinPointerType::parameter_types(type_)
                        )),
                        c") but got: (".as_ptr()
                    ),
                    &raw const parameter_types
                )),
                c")".as_ptr(),
            );
            {
                rt::temp!(t_5, string);
                {
                    ReportError_string({
                        stringstream::str__const(t_5.p(), stream);
                        t_5.live()
                    });
                    return rt::nothing();
                }
            }
        }
        {
            rt::temp!(t_6, VisitResult);
            VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut callee_result, {
                rt::ok!(Self::GenerateCopy(t_6.p(), this, &raw const callee_result));
                t_6.live()
            })
        };
        let mut arg_range = CfgAssembler::TopRange(Self::assembler(this), 0);
        let mut current: usize = 0;
        while current < vector_VisitResult::size(&raw const (*arguments).parameters.base) {
            let to_type = *vector_const_Type_ptr::op_index_const(BuiltinPointerType::parameter_types(type_), current);
            {
                rt::temp!(t_8, VisitResult);
                rt::temp!(t_7, VisitResult);
                StackRange::Extend(
                    &raw mut arg_range,
                    *VisitResult::stack_range({
                        rt::ok!(Self::GenerateImplicitConvert(t_7.p(), this, to_type, {
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                t_8.p(),
                                vector_VisitResult::op_index_const(&raw const (*arguments).parameters.base, current),
                            );
                            t_8.live()
                        }));
                        t_7.live()
                    }),
                );
            }
            current = current.wrapping_add(1);
        }
        rt::ok!(CfgAssembler::Emit(
            Self::assembler(this),
            &mut rt::scoped(Instruction::new_CallBuiltinPointerInstruction(
                &mut rt::scoped(CallBuiltinPointerInstruction::new_bool(is_tailcall, type_, arg_range.Size())).0
            ))
            .0
        ));
        if is_tailcall {
            rt::ok!(VisitResult::NeverResult(ret));
            return;
        }
        {
            rt::temp!(t_9, VisitResult);
            rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut scope, {
                VisitResult::ctor_Type_ptr_StackRange(
                    t_9.p(),
                    BuiltinPointerType::return_type(type_),
                    CfgAssembler::TopRange(Self::assembler(this), 1),
                );
                t_9.live()
            }));
        }
    }

    pub unsafe fn AddCallParameter(
        this: *mut Self,
        callable: *mut Callable,
        parameter: *mut VisitResult,
        parameter_type: *const Type,
        converted_arguments: *mut vector_VisitResult,
        argument_range: *mut StackRange,
        constexpr_arguments: *mut vector_string,
        inline_macro: bool,
    ) {
        let mut converted = VisitResult::new();
        let _converted = rt::guard(&raw mut converted);
        if vector_VisitResult::size(converted_arguments) < (*Callable::signature(callable)).implicit_count
            && TypeBase::IsTopType(VisitResult::type_(parameter) as *const TypeBase)
        {
            {
                rt::temp!(t_1, VisitResult);
                VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut converted, {
                    rt::ok!(Self::GenerateCopy(t_1.p(), this, parameter));
                    t_1.live()
                })
            };
        } else {
            {
                rt::temp!(t_3, VisitResult);
                rt::temp!(t_2, VisitResult);
                VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut converted, {
                    rt::ok!(Self::GenerateImplicitConvert(t_2.p(), this, parameter_type, {
                        VisitResult::torque_ctor_VisitResult_ref_dcf38(t_3.p(), parameter);
                        t_3.live()
                    }));
                    t_2.live()
                })
            };
        }
        vector_VisitResult::__Cr_push_back_VisitResult_ref_b85de(converted_arguments, &raw const converted);
        if !inline_macro {
            if VisitResult::IsOnStack(&raw const converted) {
                StackRange::Extend(argument_range, *VisitResult::stack_range(&raw const converted));
            } else {
                vector_string::__Cr_push_back_string_ref_4b0a3(
                    constexpr_arguments,
                    VisitResult::constexpr_value(&raw const converted),
                );
            }
        }
    }
}

pub unsafe fn GetClassInstanceTypeRange(ret: *mut pair_string_string, class_type: *const ClassType) {
    pair_string_string::ctor_07d9(ret);
    let _result = rt::guard(ret);
    if ClassType::InstanceTypeRange(class_type).to_bool() {
        // Emit the named FIRST_/LAST_ range markers rather than the integer
        // literals Torque computed at codegen time. After the metagen cutover
        // the IT values come from tools/metagen/, not from Torque, so any
        // literal here would be stale. Always use the range form, never the
        // bare _TYPE symbol: whether a class covers one instance type or a
        // range is also metagen's call (its C++-derived hierarchy can have
        // subclasses Torque doesn't know about), and DownCastForTorqueClass
        // decides equality-check vs range-check from these constants at C++
        // compile time. Both generators emit FIRST_/LAST_ markers for every
        // class, aliasing the sole value for single-instance-type classes.
        let mut type_name = rt::room!(string);
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut type_name,
                {
                    CapifyStringWithUnderscores(t_1.p(), AggregateType::name(class_type as *const AggregateType));
                    t_1.live()
                },
                c"_TYPE".as_ptr(),
            );
        }
        let _type_name = rt::guard(&raw mut type_name);
        {
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_2, pair_string_string);
            pair_string_string::__Cr_op_assign_pair_string_string_ref_ae216(ret, {
                make_pair_string_string(
                    t_2.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_3.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8(
                                    t_4.p(),
                                    c"static_cast<InstanceType>(FIRST_".as_ptr(),
                                    &raw const type_name,
                                );
                                t_4.live()
                            },
                            c")".as_ptr(),
                        );
                        t_3.live()
                    },
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_5.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8(
                                    t_6.p(),
                                    c"static_cast<InstanceType>(LAST_".as_ptr(),
                                    &raw const type_name,
                                );
                                t_6.live()
                            },
                            c")".as_ptr(),
                        );
                        t_5.live()
                    },
                );
                t_2.live()
            })
        };
    } else {
        {
            torque_ReportError_i8_array_ref_i8_array_ref_95_6ad30(c"%Min/MaxInstanceType must take a class type that is either a string or has a generated instance type range".as_ptr() as *const [i8; 107]);
            return rt::nothing();
        };
    }
    _result.forget();
}

impl ImplementationVisitor {
    pub unsafe fn GenerateCall_Callable_ptr(
        ret: *mut VisitResult,
        this: *mut Self,
        callable: *mut Callable,
        this_reference: *mut optional_LocationReference,
        arguments: *mut Arguments,
        specialization_types: *const vector_const_Type_ptr,
        is_tailcall: bool,
    ) {
        rt::check!(
            Declarable::Position(callable as *const Declarable).source.IsValid(),
            V8_Fatal,
            c"callable->Position().source.IsValid()"
        );
        let stream = *ContextualVariable_5d6f::Get();
        if !stream.is_null() {
            set_SourceId::__Cr_insert_SourceId_ref_42a83(
                &raw mut (*stream).required_builtin_includes,
                &mut Declarable::Position(callable as *const Declarable).source,
            );
        }
        let return_type = (*Callable::signature(callable)).return_type;
        if is_tailcall {
            let builtin =
                Builtin::DynamicCast(*ContextualVariable_CurrentCallable_Callable_ptr::Get() as *mut Declarable);
            if !builtin.is_null() {
                let outer_return_type = (*Callable::signature(builtin as *const Callable)).return_type;
                if !((**(return_type as *const *const Type_vtable)).IsSubtypeOf)(return_type, outer_return_type) {
                    {
                        rt::temp!(t_1, MessageBuilder);
                        rt::ok!(Error_i8_array_ref_9856(
                            t_1.p(),
                            c"Cannot tailcall, type of result is ".as_ptr() as *const [i8; 36],
                            return_type,
                            c" but should be a subtype of ".as_ptr() as *const [i8; 29],
                            outer_return_type,
                            c".".as_ptr() as *const [i8; 2]
                        ));
                        t_1.live()
                    };
                }
            } else {
                {
                    rt::temp!(t_2, MessageBuilder);
                    torque_Error_i8_array_ref_i8_array_ref_80_6497d(
                        t_2.p(),
                        c"Tail calls are only allowed from builtins".as_ptr() as *const [i8; 42],
                    );
                    t_2.live()
                };
            }
        }
        let mut inline_macro: bool =
            ((**(callable as *const *const Callable_vtable)).ShouldBeInlined)(callable, (*this).output_type_);
        let mut implicit_arguments = vector_VisitResult::new();
        let _implicit_arguments = rt::guard(&raw mut implicit_arguments);
        let mut i: usize = 0;
        while i < (*Callable::signature(callable)).implicit_count {
            {
                let mut implicit_name = rt::room!(string);
                string::__Cr_ctor_string_ref_366d5(
                    &raw mut implicit_name,
                    &raw const (**vector_Identifier_ptr::op_index_const(
                        &raw const (*Callable::signature(callable)).parameter_names,
                        i,
                    ))
                    .value,
                );
                let _implicit_name = rt::guard(&raw mut implicit_name);
                let mut val = rt::ok!(Self::TryLookupLocalValue(this, &raw const implicit_name));
                if val.to_bool() {
                    {
                        rt::large_temp!(t_4, LocationReference);
                        rt::temp!(t_3, VisitResult);
                        vector_VisitResult::__Cr_push_back_VisitResult_ref_49d48(&raw mut implicit_arguments, {
                            rt::ok!(Self::GenerateFetchFromLocation(t_3.p(), this, {
                                rt::ok!(LocalValue::GetLocationReference(
                                    t_4.p(),
                                    *optional_Binding_LocalValue_ptr::__Cr_op_deref_42cbc(&raw mut val)
                                        as *mut LocalValue,
                                    *optional_Binding_LocalValue_ptr::__Cr_op_deref_42cbc(&raw mut val)
                                ));
                                t_4.live()
                            }));
                            t_3.live()
                        });
                    }
                } else {
                    let mut unititialized = rt::room!(VisitResult);
                    {
                        rt::temp!(t_9, string);
                        rt::temp!(t_8, string);
                        rt::temp!(t_7, string);
                        rt::temp!(t_6, string);
                        rt::temp!(t_10, string);
                        rt::temp!(t_5, string);
                        VisitResult::TopTypeResult(
                            &raw mut unititialized,
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                    t_5.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                            t_6.p(),
                                            {
                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                                    t_7.p(),
                                                    {
                                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                            t_8.p(),
                                                            {
                                                                op_add_i8_char_traits_i8_allocator_i8(
                                                                    t_9.p(),
                                                                    c"implicit parameter '".as_ptr(),
                                                                    &raw const implicit_name,
                                                                );
                                                                t_9.live()
                                                            },
                                                            c"' is not defined when invoking ".as_ptr(),
                                                        );
                                                        t_8.live()
                                                    },
                                                    Callable::ReadableName(callable),
                                                );
                                                t_7.live()
                                            },
                                            c" at ".as_ptr(),
                                        );
                                        t_6.live()
                                    },
                                    {
                                        PositionAsString(t_10.p(), *ContextualVariable_e4cb::Get());
                                        t_10.live()
                                    },
                                );
                                t_5.live()
                            },
                            *vector_const_Type_ptr::op_index_const(
                                &raw const (*Callable::signature(callable)).parameter_types.types,
                                i,
                            ),
                        );
                    }
                    let _unititialized = rt::guard(&raw mut unititialized);
                    vector_VisitResult::__Cr_push_back_VisitResult_ref_b85de(
                        &raw mut implicit_arguments,
                        &raw const unititialized,
                    );
                }
                let type_ = VisitResult::type_(vector_VisitResult::back(&raw mut implicit_arguments));
                let top_type = TopType::DynamicCast(type_ as *const TypeBase);
                if !top_type.is_null() {
                    if !Declarable::IsMacro(callable as *const Declarable) || Callable::IsExternal(callable) {
                        {
                            rt::temp!(t_11, string);
                            {
                                ReportError_i8_array_ref_const_string(c"unititialized implicit parameters can only be passed to Torque-defined macros: the ".as_ptr() as *const [i8; 84], {
                                TopType::reason(t_11.p(), top_type);
                                t_11.live()
                            });
                                return rt::nothing();
                            }
                        }
                    }
                    inline_macro = true;
                }
            }
            i = i.wrapping_add(1);
        }
        let mut converted_arguments = vector_VisitResult::new();
        let _converted_arguments = rt::guard(&raw mut converted_arguments);
        let mut argument_range = CfgAssembler::TopRange(Self::assembler(this), 0);
        let mut constexpr_arguments = vector_string::__Cr_new_47bef();
        let _constexpr_arguments = rt::guard(&raw mut constexpr_arguments);
        let mut current: usize = 0;
        while current < (*Callable::signature(callable)).implicit_count {
            {
                rt::temp!(t_12, VisitResult);
                rt::ok!(Self::AddCallParameter(
                    this,
                    callable,
                    {
                        VisitResult::torque_ctor_VisitResult_ref_dcf38(
                            t_12.p(),
                            vector_VisitResult::op_index(&raw mut implicit_arguments, current),
                        );
                        t_12.live()
                    },
                    *vector_const_Type_ptr::op_index_const(
                        &raw const (*Callable::signature(callable)).parameter_types.types,
                        current
                    ),
                    &raw mut converted_arguments,
                    &raw mut argument_range,
                    &raw mut constexpr_arguments,
                    inline_macro
                ));
            }
            current = current.wrapping_add(1);
        }
        if optional_LocationReference::to_bool(this_reference) {
            let method = Method::cast(callable as *mut Declarable);
            // By now, the this reference should either be a variable, a temporary or
            // a Slice. In either case the fetch of the VisitResult should succeed.
            let mut this_value = rt::room!(VisitResult);
            VisitResult::torque_ctor_VisitResult_ref_dcf38(
                &raw mut this_value,
                LocationReference::GetVisitResult(optional_LocationReference::op_arrow(this_reference)),
            );
            let _this_value = rt::guard(&raw mut this_value);
            if inline_macro {
                let this_13 = VisitResult::type_(&raw const this_value);
                if !((**(this_13 as *const *const Type_vtable)).IsSubtypeOf)(
                    this_13,
                    Method::aggregate_type(method) as *const Type,
                ) {
                    {
                        ReportError_i8_array_ref_b068(
                            c"this parameter must be a subtype of ".as_ptr() as *const [i8; 37],
                            Method::aggregate_type(method),
                            c" but it is of type ".as_ptr() as *const [i8; 20],
                            VisitResult::type_(&raw const this_value),
                        );
                        return rt::nothing();
                    };
                }
            } else {
                {
                    rt::temp!(t_14, VisitResult);
                    rt::ok!(Self::AddCallParameter(
                        this,
                        callable,
                        {
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(t_14.p(), &raw const this_value);
                            t_14.live()
                        },
                        Method::aggregate_type(method) as *const Type,
                        &raw mut converted_arguments,
                        &raw mut argument_range,
                        &raw mut constexpr_arguments,
                        inline_macro
                    ));
                }
            }
            current = current.wrapping_add(1);
        }
        for arg in rt::each(
            vector_VisitResult::begin(&raw mut (*arguments).parameters.base).__i_,
            vector_VisitResult::end(&raw mut (*arguments).parameters.base).__i_,
        ) {
            let to_type: *const Type =
                if current >= vector_const_Type_ptr::size(Signature::types(Callable::signature(callable))) {
                    rt::ok!(TypeOracle::GetObjectType())
                } else {
                    *vector_const_Type_ptr::op_index_const(Signature::types(Callable::signature(callable)), {
                        let v_15 = current;
                        current = v_15.wrapping_add(1);
                        v_15
                    })
                };
            {
                rt::temp!(t_16, VisitResult);
                rt::ok!(Self::AddCallParameter(
                    this,
                    callable,
                    {
                        VisitResult::torque_ctor_VisitResult_ref_dcf38(t_16.p(), arg);
                        t_16.live()
                    },
                    to_type,
                    &raw mut converted_arguments,
                    &raw mut argument_range,
                    &raw mut constexpr_arguments,
                    inline_macro
                ));
            }
        }
        let label_count = LabelDeclarationVector::size(&raw const (*Callable::signature(callable)).labels);
        if label_count != vector_Binding_LocalLabel_ptr::size(&raw const (*arguments).labels) {
            rt::large!(s, stringstream);
            stringstream::ctor(s);
            let _s = rt::guard(s);
            {
                rt::temp!(t_17, string);
                rt::temp!(t_18, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            (s as *mut u8).add(16) as *mut ostream,
                                            c"unexpected number of otherwise labels for ".as_ptr(),
                                        ),
                                        Callable::ReadableName(callable),
                                    ),
                                    c" (expected ".as_ptr(),
                                ),
                                {
                                    to_string_usize(t_17.p(), label_count);
                                    t_17.live()
                                },
                            ),
                            c" found ".as_ptr(),
                        ),
                        {
                            to_string_usize(
                                t_18.p(),
                                vector_Binding_LocalLabel_ptr::size(&raw const (*arguments).labels),
                            );
                            t_18.live()
                        },
                    ),
                    c")".as_ptr(),
                )
            };
            {
                rt::temp!(t_19, string);
                {
                    ReportError_string({
                        stringstream::str__const(t_19.p(), s);
                        t_19.live()
                    });
                    return rt::nothing();
                }
            }
        }
        if Callable::IsTransitioning(callable) {
            if !Callable::IsTransitioning(*ContextualVariable_CurrentCallable_Callable_ptr::Get()) {
                rt::large!(s, stringstream);
                stringstream::ctor(s);
                let _s_2 = rt::guard(s);
                rt::ok!(op_shl_Callable_ref(
                    op_shl_char_traits_i8_i8_ptr(
                        rt::ok!(op_shl_Callable_ref(
                            (s as *mut u8).add(16) as *mut ostream,
                            *ContextualVariable_CurrentCallable_Callable_ptr::Get()
                        )),
                        c" isn't marked transitioning but calls the transitioning ".as_ptr()
                    ),
                    callable
                ));
                {
                    rt::temp!(t_20, string);
                    {
                        ReportError_string({
                            stringstream::str__const(t_20.p(), s);
                            t_20.live()
                        });
                        return rt::nothing();
                    }
                }
            }
        }
        let builtin = Builtin::DynamicCast(callable as *mut Declarable);
        if !builtin.is_null() {
            let catch_block = rt::ok!(Self::GetCatchBlock(this));
            rt::ok!(CfgAssembler::Emit(
                Self::assembler(this),
                &mut rt::scoped(Instruction::new_CallBuiltinInstruction(
                    &mut rt::scoped(CallBuiltinInstruction::new_bool(
                        is_tailcall,
                        builtin,
                        argument_range.Size(),
                        catch_block
                    ))
                    .0
                ))
                .0
            ));
            rt::ok!(Self::GenerateCatchBlock(this, catch_block));
            if is_tailcall {
                rt::ok!(VisitResult::NeverResult(ret));
            } else if Type::IsNever(return_type) {
                {
                    rt::temp!(t_22, string);
                    rt::temp!(t_21, AbortInstruction);
                    rt::temp!(t_23, Instruction);
                    rt::ok!(CfgAssembler::Emit(Self::assembler(this), {
                        *t_23.p() = Instruction::new_AbortInstruction({
                            AbortInstruction::ctor_Kind(t_21.p(), abort_instruction_kind::kUnreachable, {
                                string::ctor_0(t_22.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                                t_22.live()
                            });
                            t_21.live()
                        });
                        t_23.live()
                    }));
                }
                rt::ok!(VisitResult::NeverResult(ret));
                return;
            } else {
                let mut slot_count = rt::ok!(LoweredSlotCount(return_type));
                if Builtin::IsStub(builtin) {
                    if slot_count < 1 || slot_count > 2 {
                        {
                            torque_ReportError_i8_array_ref_usize_ref_i8_array_ref_usize_ref_95_d0308(
                                c"Builtin with stub linkage is expected to return one or two values but returns "
                                    .as_ptr() as *const [i8; 79],
                                &raw mut slot_count,
                            );
                            return rt::nothing();
                        };
                    }
                } else if slot_count != 1 {
                    {
                        torque_ReportError_i8_array_ref_usize_ref_i8_array_ref_usize_ref_95_238d5(
                            c"Builtin with JS linkage is expected to return one value but returns ".as_ptr()
                                as *const [i8; 69],
                            &raw mut slot_count,
                        );
                        return rt::nothing();
                    };
                }
                VisitResult::ctor_Type_ptr_StackRange(
                    ret,
                    return_type,
                    CfgAssembler::TopRange(Self::assembler(this), slot_count),
                );
                return;
            }
        } else {
            let macro_ = Macro::DynamicCast(callable as *mut Declarable);
            if !macro_.is_null() {
                if is_tailcall {
                    {
                        torque_ReportError_i8_array_ref_i8_array_ref_95_1a318(
                            c"can't tail call a macro".as_ptr() as *const [i8; 24]
                        );
                        return rt::nothing();
                    };
                }
                Macro::SetUsed(macro_);
                // If we're currently generating a C++ macro and it's calling another macro,
                // then we need to make sure that we also generate C++ code for the called
                // macro within the same -inl.inc file.
                if (*this).output_type_ == output_type::kCCDebug && !inline_macro {
                    let torque_macro = TorqueMacro::torque_DynamicCast_Declarable_ptr_33d36(macro_ as *mut Declarable);
                    if !torque_macro.is_null() {
                        let streams = *ContextualVariable_5d6f::Get();
                        let file: SourceId = if !streams.is_null() { (*streams).file } else { SourceId::Invalid() };
                        GlobalContext::EnsureInCCDebugOutputList(torque_macro, file);
                    }
                }
                // TODO(torque-builder): Consider a function builder here.
                if ((**(return_type as *const *const Type_vtable)).IsConstexpr)(return_type) {
                    rt::large!(result, stringstream);
                    stringstream::ctor(result);
                    let _result = rt::guard(result);
                    op_shl_char_traits_i8_i8_ptr((result as *mut u8).add(16) as *mut ostream, c"(".as_ptr());
                    let mut first: bool = true;
                    match (*this).output_type_ {
                        output_type::kCSA => {
                            if GlobalContext::output_rust() {
                                {
                                    rt::temp!(t_24, string);
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_i8_char_traits_i8_allocator_i8(
                                            (result as *mut u8).add(16) as *mut ostream,
                                            {
                                                rt::ok!(RustGenerator::MacroName(t_24.p(), macro_));
                                                t_24.live()
                                            },
                                        ),
                                        c"(state_".as_ptr(),
                                    )
                                };
                                first = false;
                            } else {
                                let extern_macro =
                                    ExternMacro::torque_DynamicCast_Declarable_ptr_cf544(macro_ as *mut Declarable);
                                if !extern_macro.is_null() {
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_i8_char_traits_i8_allocator_i8(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_i8_char_traits_i8_allocator_i8(
                                                    (result as *mut u8).add(16) as *mut ostream,
                                                    ExternMacro::external_assembler_name(extern_macro),
                                                ),
                                                c"(state_).".as_ptr(),
                                            ),
                                            Callable::ExternalName(extern_macro as *const Callable),
                                        ),
                                        c"(".as_ptr(),
                                    );
                                } else {
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_i8_char_traits_i8_allocator_i8(
                                            (result as *mut u8).add(16) as *mut ostream,
                                            Callable::ExternalName(macro_ as *const Callable),
                                        ),
                                        c"(state_".as_ptr(),
                                    );
                                    first = false;
                                }
                            }
                        }
                        output_type::kCCDebug => {
                            let extern_macro =
                                ExternMacro::torque_DynamicCast_Declarable_ptr_cf544(macro_ as *mut Declarable);
                            rt::check!(!extern_macro.is_null(), V8_Fatal, c"(extern_macro) != nullptr");
                            {
                                rt::temp!(t_25, string);
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        (result as *mut u8).add(16) as *mut ostream,
                                        {
                                            ExternMacro::CCDebugName(t_25.p(), extern_macro);
                                            t_25.live()
                                        },
                                    ),
                                    c"(accessor".as_ptr(),
                                )
                            };
                            first = false;
                        }
                        _ => {}
                    }
                    for arg in rt::each(
                        vector_VisitResult::begin(&raw mut converted_arguments).__i_,
                        vector_VisitResult::end(&raw mut converted_arguments).__i_,
                    ) {
                        if !first {
                            op_shl_char_traits_i8_i8_ptr((result as *mut u8).add(16) as *mut ostream, c", ".as_ptr());
                        }
                        first = false;
                        op_shl_i8_char_traits_i8_allocator_i8(
                            (result as *mut u8).add(16) as *mut ostream,
                            VisitResult::constexpr_value(arg),
                        );
                    }
                    op_shl_char_traits_i8_i8_ptr((result as *mut u8).add(16) as *mut ostream, c"))".as_ptr());
                    {
                        rt::temp!(t_26, string);
                        VisitResult::ctor_Type_ptr_string_ref(ret, return_type, {
                            stringstream::str__const(t_26.p(), result);
                            t_26.live()
                        });
                    }
                } else if inline_macro {
                    let mut label_blocks = vector_Block_ptr::new();
                    let _label_blocks = rt::guard(&raw mut label_blocks);
                    vector_Block_ptr::reserve(
                        &raw mut label_blocks,
                        vector_Binding_LocalLabel_ptr::size(&raw const (*arguments).labels),
                    );
                    for label in rt::values(
                        vector_Binding_LocalLabel_ptr::begin(&raw mut (*arguments).labels).__i_,
                        vector_Binding_LocalLabel_ptr::end(&raw mut (*arguments).labels).__i_,
                    ) {
                        vector_Block_ptr::__Cr_push_back_Block_ptr_ref_8fe4b(
                            &raw mut label_blocks,
                            &raw const (*label).base.block,
                        );
                    }
                    {
                        rt::large_temp!(t_27, optional_LocationReference);
                        rt::ok!(Self::InlineMacro(
                            ret,
                            this,
                            macro_,
                            {
                                optional_LocationReference::__Cr_ctor_optional_LocationReference_ref_6d47f(
                                    t_27.p(),
                                    this_reference,
                                );
                                t_27.live()
                            },
                            &raw const converted_arguments,
                            &raw const label_blocks
                        ));
                    }
                    return;
                } else if vector_Binding_LocalLabel_ptr::empty(&raw const (*arguments).labels)
                    && return_type != rt::ok!(TypeOracle::GetNeverType())
                {
                    let catch_block = rt::ok!(Self::GetCatchBlock(this));
                    {
                        rt::temp!(t_29, vector_string);
                        rt::temp!(t_28, CallCsaMacroInstruction);
                        rt::temp!(t_30, Instruction);
                        rt::ok!(CfgAssembler::Emit(Self::assembler(this), {
                            *t_30.p() = Instruction::new_CallCsaMacroInstruction({
                                CallCsaMacroInstruction::ctor_Macro_ptr(
                                    t_28.p(),
                                    macro_,
                                    {
                                        *t_29.p() = vector_string::__Cr_new_vector_string_ref_06d32(
                                            &raw mut constexpr_arguments,
                                        );
                                        t_29.live()
                                    },
                                    catch_block,
                                );
                                t_28.live()
                            });
                            t_30.live()
                        }));
                    }
                    rt::ok!(Self::GenerateCatchBlock(this, catch_block));
                    let return_slot_count = rt::ok!(LoweredSlotCount(return_type));
                    VisitResult::ctor_Type_ptr_StackRange(
                        ret,
                        return_type,
                        CfgAssembler::TopRange(Self::assembler(this), return_slot_count),
                    );
                    return;
                } else {
                    let mut return_continuation = optional_Block_ptr::new();
                    if return_type != rt::ok!(TypeOracle::GetNeverType()) {
                        return_continuation = optional_Block_ptr::new_Block_ptr_0(CfgAssembler::NewBlock(
                            Self::assembler(this),
                            &mut rt::scoped(optional_Stack_const_Type_ptr::new(nullopt)).0,
                            false,
                        ));
                    }
                    let mut label_blocks = vector_Block_ptr::new();
                    let _label_blocks_2 = rt::guard(&raw mut label_blocks);
                    for _ in 0..label_count {
                        vector_Block_ptr::__Cr_push_back_Block_ptr_ref_dd65d(
                            &raw mut label_blocks,
                            &mut CfgAssembler::NewBlock(
                                Self::assembler(this),
                                &mut rt::scoped(optional_Stack_const_Type_ptr::new(nullopt)).0,
                                false,
                            ),
                        );
                    }
                    let catch_block = rt::ok!(Self::GetCatchBlock(this));
                    {
                        rt::temp!(t_32, vector_string);
                        rt::temp!(t_33, vector_Block_ptr);
                        rt::temp!(t_31, CallCsaMacroAndBranchInstruction);
                        rt::temp!(t_34, Instruction);
                        rt::ok!(CfgAssembler::Emit(Self::assembler(this), {
                            *t_34.p() = Instruction::new_CallCsaMacroAndBranchInstruction({
                                CallCsaMacroAndBranchInstruction::ctor_Macro_ptr(
                                    t_31.p(),
                                    macro_,
                                    {
                                        vector_string::__Cr_ctor_vector_string_ref_d842b(
                                            t_32.p(),
                                            &raw const constexpr_arguments,
                                        );
                                        t_32.live()
                                    },
                                    return_continuation,
                                    {
                                        vector_Block_ptr::ctor(t_33.p(), &raw const label_blocks);
                                        t_33.live()
                                    },
                                    catch_block,
                                );
                                t_31.live()
                            });
                            t_34.live()
                        }));
                    }
                    rt::ok!(Self::GenerateCatchBlock(this, catch_block));
                    for i in 0..label_count {
                        let label = *vector_Binding_LocalLabel_ptr::op_index(&raw mut (*arguments).labels, i);
                        let callee_label_parameters = vector_const_Type_ptr::size(
                            &raw const (*LabelDeclarationVector::op_index(
                                &raw const (*Callable::signature(callable)).labels,
                                i,
                            ))
                            .types,
                        );
                        if vector_const_Type_ptr::size(&raw const (*label).base.parameter_types)
                            != callee_label_parameters
                        {
                            rt::large!(s, stringstream);
                            stringstream::ctor(s);
                            let _s_3 = rt::guard(s);
                            {
                                rt::temp!(t_35, string);
                                rt::temp!(t_36, string);
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_i8_char_traits_i8_allocator_i8(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    op_shl_i8_char_traits_i8_allocator_i8(
                                                        op_shl_char_traits_i8_i8_ptr(
                                                            (s as *mut u8).add(16) as *mut ostream,
                                                            c"label ".as_ptr(),
                                                        ),
                                                        Binding_LocalLabel::name(label),
                                                    ),
                                                    c" doesn't have the right number of parameters (found ".as_ptr(),
                                                ),
                                                {
                                                    to_string_usize(
                                                        t_35.p(),
                                                        vector_const_Type_ptr::size(
                                                            &raw const (*label).base.parameter_types,
                                                        ),
                                                    );
                                                    t_35.live()
                                                },
                                            ),
                                            c" expected ".as_ptr(),
                                        ),
                                        {
                                            to_string_usize(t_36.p(), callee_label_parameters);
                                            t_36.live()
                                        },
                                    ),
                                    c")".as_ptr(),
                                )
                            };
                            {
                                rt::temp!(t_37, string);
                                {
                                    ReportError_string({
                                        stringstream::str__const(t_37.p(), s);
                                        t_37.live()
                                    });
                                    return rt::nothing();
                                }
                            }
                        }
                        CfgAssembler::Bind(
                            Self::assembler(this),
                            *vector_Block_ptr::op_index(&raw mut label_blocks, i),
                        );
                        {
                            rt::temp!(t_38, vector_const_Type_ptr);
                            rt::ok!(CfgAssembler::Goto_usize(
                                Self::assembler(this),
                                (*label).base.block,
                                vector_const_Type_ptr::size({
                                    rt::ok!(LowerParameterTypes(
                                        t_38.p(),
                                        &raw const (*LabelDeclarationVector::op_index(
                                            &raw const (*Callable::signature(callable)).labels,
                                            i
                                        ))
                                        .types
                                    ));
                                    t_38.live()
                                })
                            ))
                        };
                        let mut j: usize = 0;
                        let range_4: *const vector_const_Type_ptr = &raw const (*LabelDeclarationVector::op_index(
                            &raw const (*Callable::signature(callable)).labels,
                            i,
                        ))
                        .types;
                        for t in rt::values(
                            vector_const_Type_ptr::begin_const(range_4).__i_,
                            vector_const_Type_ptr::end_const(range_4).__i_,
                        ) {
                            let parameter_type =
                                *vector_const_Type_ptr::op_index(&raw mut (*label).base.parameter_types, j);
                            if !((**(t as *const *const Type_vtable)).IsSubtypeOf)(t, parameter_type) {
                                {
                                    ReportError_i8_array_ref_a16c(
                                        c"mismatch of label parameters (label expects ".as_ptr() as *const [i8; 45],
                                        parameter_type,
                                        c" but macro produces ".as_ptr() as *const [i8; 21],
                                        t,
                                        c" for parameter ".as_ptr() as *const [i8; 16],
                                        &mut i.wrapping_add(1),
                                        c")".as_ptr() as *const [i8; 2],
                                    );
                                    return rt::nothing();
                                };
                            }
                            j = j.wrapping_add(1);
                        }
                    }
                    if return_continuation.to_bool() {
                        CfgAssembler::Bind(
                            Self::assembler(this),
                            *optional_Block_ptr::__Cr_op_deref_ed81f(&raw mut return_continuation),
                        );
                        let return_slot_count = rt::ok!(LoweredSlotCount(return_type));
                        VisitResult::ctor_Type_ptr_StackRange(
                            ret,
                            return_type,
                            CfgAssembler::TopRange(Self::assembler(this), return_slot_count),
                        );
                        return;
                    } else {
                        rt::ok!(VisitResult::NeverResult(ret));
                        return;
                    }
                }
            } else {
                let runtime_function = RuntimeFunction::DynamicCast(callable as *mut Declarable);
                if !runtime_function.is_null() {
                    let catch_block = rt::ok!(Self::GetCatchBlock(this));
                    rt::ok!(CfgAssembler::Emit(
                        Self::assembler(this),
                        &mut rt::scoped(Instruction::new_CallRuntimeInstruction(
                            &mut rt::scoped(CallRuntimeInstruction::new_bool(
                                is_tailcall,
                                runtime_function,
                                argument_range.Size(),
                                catch_block
                            ))
                            .0
                        ))
                        .0
                    ));
                    rt::ok!(Self::GenerateCatchBlock(this, catch_block));
                    if is_tailcall || return_type == rt::ok!(TypeOracle::GetNeverType()) {
                        rt::ok!(VisitResult::NeverResult(ret));
                    } else {
                        let mut slot_count = rt::ok!(LoweredSlotCount(return_type));
                        // TODO(turbofan): Actually, runtime functions have to return a value, so
                        // we should assert slot_count == 1 here.
                        VisitResult::ctor_Type_ptr_StackRange(
                            ret,
                            return_type,
                            CfgAssembler::TopRange(Self::assembler(this), slot_count),
                        );
                    }
                } else {
                    let intrinsic = Intrinsic::DynamicCast(callable as *mut Declarable);
                    if !intrinsic.is_null() {
                        if op_eq_i8_char_traits_i8_allocator_i8(
                            Callable::ExternalName(intrinsic as *const Callable),
                            c"%SizeOf".as_ptr(),
                        ) {
                            if vector_const_Type_ptr::size(specialization_types) != 1 {
                                {
                                    torque_ReportError_i8_array_ref_i8_array_ref_95_8d569(
                                        c"%SizeOf must take a single type parameter".as_ptr() as *const [i8; 42],
                                    );
                                    return rt::nothing();
                                };
                            }
                            let type_ = *vector_const_Type_ptr::op_index_const(specialization_types, 0);
                            let mut size_string = rt::room!(string);
                            string::ctor(&raw mut size_string);
                            let _size_string = rt::guard(&raw mut size_string);
                            {
                                let mut size = rt::room!(optional_tuple_usize_string);
                                rt::ok!(SizeOf(&raw mut size, type_));
                                let _size = rt::guard(&raw mut size);
                                if optional_tuple_usize_string::to_bool(&raw const size) {
                                    string::__Cr_op_assign_string_ref_d0e05(
                                        &raw mut size_string,
                                        get_1_usize_string(optional_tuple_usize_string::__Cr_op_deref_e1566(
                                            &raw mut size,
                                        )),
                                    );
                                } else {
                                    {
                                        rt::temp!(t_39, MessageBuilder);
                                        rt::ok!(Error_i8_array_ref_96dd(
                                            t_39.p(),
                                            c"size of ".as_ptr() as *const [i8; 9],
                                            type_,
                                            c" is not known.".as_ptr() as *const [i8; 15]
                                        ));
                                        t_39.live()
                                    };
                                }
                            }
                            rt::ok!(CppConstant(ret, return_type, &raw const size_string));
                        } else if op_eq_i8_char_traits_i8_allocator_i8(
                            Callable::ExternalName(intrinsic as *const Callable),
                            c"%ClassHasMapConstant".as_ptr(),
                        ) {
                            let type_ = *vector_const_Type_ptr::op_index_const(specialization_types, 0);
                            let class_type = ClassType::torque_DynamicCast_TypeBase_ptr_1698a(type_ as *const TypeBase);
                            if class_type.is_null() {
                                {
                                    torque_ReportError_i8_array_ref_i8_array_ref_95_6771a(
                                        c"%ClassHasMapConstant must take a class type parameter".as_ptr()
                                            as *const [i8; 54],
                                    );
                                    return rt::nothing();
                                };
                            }
                            // If the class isn't actually used as the parameter to a TNode,
                            // then we can't rely on the class existing in C++ or being of the same
                            // type (e.g. it could be a template), so don't use the template CSA
                            // machinery for accessing the class' map.
                            if {
                                rt::temp!(t_40, string);
                                !op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                                    AggregateType::name(class_type as *const AggregateType),
                                    {
                                        rt::ok!(Type::GetGeneratedTNodeTypeName(t_40.p(), class_type as *const Type));
                                        t_40.live()
                                    },
                                )
                            } {
                                {
                                    rt::temp!(t_41, string);
                                    VisitResult::ctor_Type_ptr_string_ref(ret, return_type, {
                                        string::ctor_0(t_41.p(), c"false".as_ptr(), rt::zeroed!(allocator_i8));
                                        t_41.live()
                                    });
                                }
                                return;
                            } else if GlobalContext::output_rust() {
                                {
                                    rt::temp!(t_44, string);
                                    rt::temp!(t_43, string);
                                    rt::temp!(t_42, string);
                                    VisitResult::ctor_Type_ptr_string_ref(ret, return_type, {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                            t_42.p(),
                                            {
                                                RustBorder::TypedFunction(
                                                    t_43.p(),
                                                    {
                                                        string::ctor_0(
                                                            t_44.p(),
                                                            c"ClassHasMapConstant".as_ptr(),
                                                            rt::zeroed!(allocator_i8),
                                                        );
                                                        t_44.live()
                                                    },
                                                    AggregateType::name(class_type as *const AggregateType),
                                                );
                                                t_43.live()
                                            },
                                            c"(state_)".as_ptr(),
                                        );
                                        t_42.live()
                                    });
                                }
                                return;
                            } else {
                                {
                                    rt::temp!(t_47, string);
                                    rt::temp!(t_46, string);
                                    rt::temp!(t_45, string);
                                    VisitResult::ctor_Type_ptr_string_ref(ret, return_type, {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                            t_45.p(),
                                            {
                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                                    t_46.p(),
                                                    {
                                                        string::ctor_0(
                                                            t_47.p(),
                                                            c"CodeStubAssembler(state_).ClassHasMapConstant<".as_ptr(),
                                                            rt::zeroed!(allocator_i8),
                                                        );
                                                        t_47.live()
                                                    },
                                                    AggregateType::name(class_type as *const AggregateType),
                                                );
                                                t_46.live()
                                            },
                                            c">()".as_ptr(),
                                        );
                                        t_45.live()
                                    });
                                }
                                return;
                            }
                        } else if op_eq_i8_char_traits_i8_allocator_i8(
                            Callable::ExternalName(intrinsic as *const Callable),
                            c"%MinInstanceType".as_ptr(),
                        ) {
                            if vector_const_Type_ptr::size(specialization_types) != 1 {
                                {
                                    torque_ReportError_i8_array_ref_i8_array_ref_95_c7aae(
                                        c"%MinInstanceType must take a single type parameter".as_ptr()
                                            as *const [i8; 51],
                                    );
                                    return rt::nothing();
                                };
                            }
                            let type_ = *vector_const_Type_ptr::op_index_const(specialization_types, 0);
                            let class_type = ClassType::torque_DynamicCast_TypeBase_ptr_1698a(type_ as *const TypeBase);
                            if class_type.is_null() {
                                {
                                    torque_ReportError_i8_array_ref_i8_array_ref_95_15ea6(
                                        c"%MinInstanceType must take a class type parameter".as_ptr()
                                            as *const [i8; 50],
                                    );
                                    return rt::nothing();
                                };
                            }
                            let mut instance_types = rt::room!(pair_string_string);
                            rt::ok!(GetClassInstanceTypeRange(&raw mut instance_types, class_type));
                            let _instance_types = rt::guard(&raw mut instance_types);
                            rt::ok!(CppConstant(ret, return_type, &raw const instance_types.first));
                            return;
                        } else if op_eq_i8_char_traits_i8_allocator_i8(
                            Callable::ExternalName(intrinsic as *const Callable),
                            c"%MaxInstanceType".as_ptr(),
                        ) {
                            if vector_const_Type_ptr::size(specialization_types) != 1 {
                                {
                                    torque_ReportError_i8_array_ref_i8_array_ref_95_c7aae(
                                        c"%MaxInstanceType must take a single type parameter".as_ptr()
                                            as *const [i8; 51],
                                    );
                                    return rt::nothing();
                                };
                            }
                            let type_ = *vector_const_Type_ptr::op_index_const(specialization_types, 0);
                            let class_type = ClassType::torque_DynamicCast_TypeBase_ptr_1698a(type_ as *const TypeBase);
                            if class_type.is_null() {
                                {
                                    torque_ReportError_i8_array_ref_i8_array_ref_95_15ea6(
                                        c"%MaxInstanceType must take a class type parameter".as_ptr()
                                            as *const [i8; 50],
                                    );
                                    return rt::nothing();
                                };
                            }
                            let mut instance_types = rt::room!(pair_string_string);
                            rt::ok!(GetClassInstanceTypeRange(&raw mut instance_types, class_type));
                            let _instance_types_2 = rt::guard(&raw mut instance_types);
                            rt::ok!(CppConstant(ret, return_type, &raw const instance_types.second));
                            return;
                        } else if op_eq_i8_char_traits_i8_allocator_i8(
                            Callable::ExternalName(intrinsic as *const Callable),
                            c"%RawConstexprCast".as_ptr(),
                        ) {
                            if vector_const_Type_ptr::size(
                                &raw const (*Callable::signature(intrinsic as *const Callable)).parameter_types.types,
                            ) != 1
                                || vector_string::__Cr_size_const_63bba(&raw const constexpr_arguments) != 1
                            {
                                {
                                    torque_ReportError_i8_array_ref_i8_array_ref_95_65e9e(
                                        c"%RawConstexprCast must take a single parameter with constexpr type".as_ptr()
                                            as *const [i8; 67],
                                    );
                                    return rt::nothing();
                                };
                            }
                            if !((**(return_type as *const *const Type_vtable)).IsConstexpr)(return_type) {
                                rt::large!(s, stringstream);
                                stringstream::ctor(s);
                                let _s_4 = rt::guard(s);
                                op_shl_char_traits_i8_i8_ptr(
                                    rt::ok!(op_shl((s as *mut u8).add(16) as *mut ostream, return_type)),
                                    c" return type for %RawConstexprCast is not constexpr".as_ptr(),
                                );
                                {
                                    rt::temp!(t_48, string);
                                    {
                                        ReportError_string({
                                            stringstream::str__const(t_48.p(), s);
                                            t_48.live()
                                        });
                                        return rt::nothing();
                                    }
                                }
                            }
                            if GlobalContext::output_rust() {
                                {
                                    rt::temp!(t_49, string);
                                    VisitResult::ctor_Type_ptr_string_ref(ret, return_type, {
                                        rt::ok!(RustBorder::StaticCast(
                                            t_49.p(),
                                            return_type,
                                            *vector_const_Type_ptr::op_index_const(
                                                &raw const (*Callable::signature(intrinsic as *const Callable))
                                                    .parameter_types
                                                    .types,
                                                0
                                            ),
                                            vector_string::__Cr_op_index_usize_17402(&raw mut constexpr_arguments, 0)
                                        ));
                                        t_49.live()
                                    });
                                }
                                return;
                            }
                            rt::large!(result, stringstream);
                            stringstream::ctor(result);
                            let _result_2 = rt::guard(result);
                            {
                                rt::temp!(t_50, string);
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            (result as *mut u8).add(16) as *mut ostream,
                                            c"static_cast<".as_ptr(),
                                        ),
                                        {
                                            rt::ok!(Type::GetGeneratedTypeName(t_50.p(), return_type));
                                            t_50.live()
                                        },
                                    ),
                                    c">(".as_ptr(),
                                )
                            };
                            op_shl_i8_char_traits_i8_allocator_i8(
                                (result as *mut u8).add(16) as *mut ostream,
                                vector_string::__Cr_op_index_usize_17402(&raw mut constexpr_arguments, 0),
                            );
                            op_shl_char_traits_i8_i8_ptr((result as *mut u8).add(16) as *mut ostream, c")".as_ptr());
                            {
                                rt::temp!(t_51, string);
                                VisitResult::ctor_Type_ptr_string_ref(ret, return_type, {
                                    stringstream::str__const(t_51.p(), result);
                                    t_51.live()
                                });
                            }
                            return;
                        } else if op_eq_i8_char_traits_i8_allocator_i8(
                            Callable::ExternalName(intrinsic as *const Callable),
                            c"%IndexedFieldLength".as_ptr(),
                        ) {
                            let type_ = *vector_const_Type_ptr::op_index_const(specialization_types, 0);
                            let class_type = ClassType::torque_DynamicCast_TypeBase_ptr_1698a(type_ as *const TypeBase);
                            if class_type.is_null() {
                                {
                                    torque_ReportError_i8_array_ref_i8_array_ref_95_79d31(
                                        c"%IndexedFieldLength must take a class type parameter".as_ptr()
                                            as *const [i8; 53],
                                    );
                                    return rt::nothing();
                                };
                            }
                            let field: *const Field = {
                                rt::temp!(t_52, string);
                                rt::ok!(AggregateType::LookupField(class_type as *const AggregateType, {
                                    UnquoteConstexprString(
                                        t_52.p(),
                                        vector_string::__Cr_op_index_usize_17402(&raw mut constexpr_arguments, 0),
                                    );
                                    t_52.live()
                                }))
                            };
                            {
                                rt::temp!(t_53, VisitResult);
                                rt::ok!(Self::GenerateArrayLength(
                                    ret,
                                    this,
                                    {
                                        VisitResult::ctor_Type_ptr_StackRange(t_53.p(), type_, argument_range);
                                        t_53.live()
                                    },
                                    field
                                ));
                            }
                            return;
                        } else if op_eq_i8_char_traits_i8_allocator_i8(
                            Callable::ExternalName(intrinsic as *const Callable),
                            c"%MakeLazy".as_ptr(),
                        ) {
                            if TypeBase::IsStructType(
                                *vector_const_Type_ptr::op_index_const(specialization_types, 0) as *const TypeBase
                            ) {
                                {
                                    torque_ReportError_i8_array_ref_i8_array_ref_95_ca03d(
                                        c"%MakeLazy can't use macros that return structs".as_ptr() as *const [i8; 47],
                                    );
                                    return rt::nothing();
                                };
                            }
                            let mut getter_name = rt::room!(string);
                            UnquoteConstexprString(
                                &raw mut getter_name,
                                vector_string::__Cr_op_index_usize_17402(&raw mut constexpr_arguments, 0),
                            );
                            let _getter_name = rt::guard(&raw mut getter_name);
                            // Normally the parser would split namespace names for us, but we
                            // sidestepped it by putting the macro name in a string literal.
                            let mut qualified_getter_name = rt::room!(QualifiedName);
                            QualifiedName::Parse(
                                &raw mut qualified_getter_name,
                                string::to_string_view(&raw const getter_name),
                            );
                            let _qualified_getter_name = rt::guard(&raw mut qualified_getter_name);
                            // converted_arguments contains all of the arguments to %MakeLazy. We're
                            // looking for a function that takes all but the first.
                            let mut arguments_to_getter = Arguments::new();
                            let _arguments_to_getter = rt::guard(&raw mut arguments_to_getter);
                            vector_VisitResult::insert___wrap_iter_VisitResult_ptr_0(
                                &raw mut arguments_to_getter.parameters.base,
                                __wrap_iter_const_VisitResult_ptr::new_VisitResult_ptr_0(vector_VisitResult::begin(
                                    &raw mut arguments_to_getter.parameters.base,
                                )),
                                vector_VisitResult::begin(&raw mut converted_arguments).op_add(1),
                                vector_VisitResult::end(&raw mut converted_arguments),
                            );
                            let callable_macro: *mut Callable = {
                                rt::temp!(t_54, vector_Declarable_ptr);
                                rt::temp!(t_55, vector_const_Type_ptr);
                                rt::ok!(Self::LookupCallable_vector_Declarable_ptr(
                                    this,
                                    &raw const qualified_getter_name,
                                    {
                                        rt::ok!(Declarations::Lookup(t_54.p(), &raw const qualified_getter_name));
                                        t_54.live()
                                    },
                                    &raw const arguments_to_getter,
                                    {
                                        *t_55.p() = vector_const_Type_ptr::new();
                                        t_55.live()
                                    }
                                ))
                            };
                            let getter = Macro::DynamicCast(callable_macro as *mut Declarable);
                            if getter.is_null() || Declarable::IsMethod(getter as *const Declarable) {
                                {
                                    torque_ReportError_i8_array_ref_i8_array_ref_95_2c2b3(
                                        c"%MakeLazy expects a macro, not builtin or other type of callable".as_ptr()
                                            as *const [i8; 65],
                                    );
                                    return rt::nothing();
                                };
                            }
                            if !LabelDeclarationVector::empty(
                                &raw const (*Callable::signature(getter as *const Callable)).labels,
                            ) {
                                {
                                    torque_ReportError_i8_array_ref_i8_array_ref_95_8d569(
                                        c"%MakeLazy requires a macro with no labels".as_ptr() as *const [i8; 42],
                                    );
                                    return rt::nothing();
                                };
                            }
                            let this_56 = (*Callable::signature(getter as *const Callable)).return_type;
                            if !((**(this_56 as *const *const Type_vtable)).IsSubtypeOf)(
                                this_56,
                                *vector_const_Type_ptr::op_index_const(specialization_types, 0),
                            ) {
                                {
                                    ReportError_i8_array_ref_c0bf(
                                        c"%MakeLazy expected return type ".as_ptr() as *const [i8; 32],
                                        *vector_const_Type_ptr::op_index_const(specialization_types, 0),
                                        c" but found ".as_ptr() as *const [i8; 12],
                                        (*Callable::signature(getter as *const Callable)).return_type,
                                    );
                                    return rt::nothing();
                                };
                            }
                            if (*Callable::signature(getter as *const Callable)).implicit_count > 0 {
                                {
                                    torque_ReportError_i8_array_ref_i8_array_ref_95_83fca(
                                        c"Implicit parameters are not yet supported in %MakeLazy".as_ptr()
                                            as *const [i8; 55],
                                    );
                                    return rt::nothing();
                                };
                            }
                            Macro::SetUsed(getter);
                            let mut converted_arguments_for_getter = vector_VisitResult::new();
                            let _converted_arguments_for_getter = rt::guard(&raw mut converted_arguments_for_getter);
                            let mut argument_range_for_getter = CfgAssembler::TopRange(Self::assembler(this), 0);
                            let mut constexpr_arguments_for_getter = vector_string::__Cr_new_47bef();
                            let _constexpr_arguments_for_getter = rt::guard(&raw mut constexpr_arguments_for_getter);
                            let mut arg_count: usize = 0;
                            for arg in rt::each(
                                vector_VisitResult::begin(&raw mut arguments_to_getter.parameters.base).__i_,
                                vector_VisitResult::end(&raw mut arguments_to_getter.parameters.base).__i_,
                            ) {
                                let to_type = *vector_const_Type_ptr::op_index_const(
                                    Signature::types(Callable::signature(getter as *const Callable)),
                                    arg_count,
                                );
                                arg_count = arg_count.wrapping_add(1);
                                {
                                    rt::temp!(t_57, VisitResult);
                                    rt::ok!(Self::AddCallParameter(
                                        this,
                                        getter as *mut Callable,
                                        {
                                            VisitResult::torque_ctor_VisitResult_ref_dcf38(t_57.p(), arg);
                                            t_57.live()
                                        },
                                        to_type,
                                        &raw mut converted_arguments_for_getter,
                                        &raw mut argument_range_for_getter,
                                        &raw mut constexpr_arguments_for_getter,
                                        false
                                    ));
                                }
                            }
                            // Now that the arguments are prepared, emit the instruction that consumes
                            // them.
                            rt::ok!(CfgAssembler::Emit(
                                Self::assembler(this),
                                &mut rt::scoped(Instruction::new_MakeLazyNodeInstruction(
                                    &mut rt::scoped(MakeLazyNodeInstruction::new_Macro_ptr(
                                        getter,
                                        return_type,
                                        &mut rt::scoped(vector_string::__Cr_new_vector_string_ref_06d32(
                                            &raw mut constexpr_arguments_for_getter
                                        ))
                                        .0
                                    ))
                                    .0
                                ))
                                .0
                            ));
                            VisitResult::ctor_Type_ptr_StackRange(
                                ret,
                                return_type,
                                CfgAssembler::TopRange(Self::assembler(this), 1),
                            );
                            return;
                        } else if op_eq_i8_char_traits_i8_allocator_i8(
                            Callable::ExternalName(intrinsic as *const Callable),
                            c"%FieldSlice".as_ptr(),
                        ) {
                            let type_ = *vector_const_Type_ptr::op_index_const(specialization_types, 0);
                            let class_type = ClassType::torque_DynamicCast_TypeBase_ptr_1698a(type_ as *const TypeBase);
                            if class_type.is_null() {
                                {
                                    torque_ReportError_i8_array_ref_i8_array_ref_95_7c001(
                                        c"The first type parameter to %FieldSlice must be a class".as_ptr()
                                            as *const [i8; 56],
                                    );
                                    return rt::nothing();
                                };
                            }
                            let field: *const Field = {
                                rt::temp!(t_58, string);
                                rt::ok!(AggregateType::LookupField(class_type as *const AggregateType, {
                                    UnquoteConstexprString(
                                        t_58.p(),
                                        vector_string::__Cr_op_index_usize_17402(&raw mut constexpr_arguments, 0),
                                    );
                                    t_58.live()
                                }))
                            };
                            let expected_slice_type: *const Type = if (*field).const_qualified {
                                rt::ok!(TypeOracle::GetConstSliceType((*field).name_and_type.type_))
                            } else {
                                rt::ok!(TypeOracle::GetMutableSliceType((*field).name_and_type.type_))
                            };
                            let declared_slice_type = *vector_const_Type_ptr::op_index_const(specialization_types, 1);
                            if expected_slice_type != declared_slice_type {
                                {
                                    rt::temp!(t_59, MessageBuilder);
                                    torque_Error_i8_array_ref_i8_array_ref_80_f4869(t_59.p(), c"The second type parameter to %FieldSlice must be the precise slice type for the named field".as_ptr() as *const [i8; 92]);
                                    t_59.live()
                                };
                            }
                            rt::large!(ref_, LocationReference);
                            {
                                rt::temp!(t_60, VisitResult);
                                rt::ok!(Self::GenerateFieldReference(
                                    ref_,
                                    this,
                                    {
                                        VisitResult::ctor_Type_ptr_StackRange(t_60.p(), type_, argument_range);
                                        t_60.live()
                                    },
                                    field,
                                    class_type,
                                    true
                                ));
                            }
                            let _ref = rt::guard(ref_);
                            if !LocationReference::IsHeapSlice(ref_) {
                                {
                                    torque_ReportError_i8_array_ref_i8_array_ref_95_15ea6(
                                        c"%FieldSlice expected an indexed or optional field".as_ptr()
                                            as *const [i8; 50],
                                    );
                                    return rt::nothing();
                                };
                            }
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(ret, LocationReference::heap_slice(ref_));
                            return;
                        } else {
                            {
                                rt::temp!(t_62, vector_const_Type_ptr);
                                rt::temp!(t_63, vector_string);
                                rt::temp!(t_61, CallIntrinsicInstruction);
                                rt::temp!(t_64, Instruction);
                                rt::ok!(CfgAssembler::Emit(Self::assembler(this), {
                                    *t_64.p() = Instruction::new_CallIntrinsicInstruction({
                                        CallIntrinsicInstruction::ctor_Intrinsic_ptr(
                                            t_61.p(),
                                            intrinsic,
                                            {
                                                vector_const_Type_ptr::ctor_vector_const_Type_ptr_ref(
                                                    t_62.p(),
                                                    specialization_types,
                                                );
                                                t_62.live()
                                            },
                                            {
                                                vector_string::__Cr_ctor_vector_string_ref_d842b(
                                                    t_63.p(),
                                                    &raw const constexpr_arguments,
                                                );
                                                t_63.live()
                                            },
                                        );
                                        t_61.live()
                                    });
                                    t_64.live()
                                }));
                            }
                            let return_slot_count = rt::ok!(LoweredSlotCount(
                                (*Callable::signature(intrinsic as *const Callable)).return_type
                            ));
                            VisitResult::ctor_Type_ptr_StackRange(
                                ret,
                                return_type,
                                CfgAssembler::TopRange(Self::assembler(this), return_slot_count),
                            );
                            return;
                        }
                    } else {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
            }
        }
    }

    pub unsafe fn GenerateCall_QualifiedName_ref(
        ret: *mut VisitResult,
        this: *mut Self,
        callable_name: *const QualifiedName,
        arguments: *mut Arguments,
        specialization_types: *const vector_const_Type_ptr,
        is_tailcall: bool,
    ) {
        let callable: *mut Callable = {
            rt::temp!(t_1, vector_Declarable_ptr);
            rt::ok!(Self::LookupCallable_vector_Declarable_ptr(
                this,
                callable_name,
                {
                    rt::ok!(Declarations::Lookup(t_1.p(), callable_name));
                    t_1.live()
                },
                arguments,
                specialization_types
            ))
        };
        {
            rt::large_temp!(t_2, optional_LocationReference);
            rt::temp!(t_3, Arguments);
            rt::ok!(Self::GenerateCall_Callable_ptr(
                ret,
                this,
                callable,
                {
                    optional_LocationReference::ctor_nullopt_t(t_2.p(), nullopt);
                    t_2.live()
                },
                {
                    Arguments::ctor(t_3.p(), arguments);
                    t_3.live()
                },
                specialization_types,
                is_tailcall
            ));
        }
    }

    pub unsafe fn Visit_CallExpression_ptr(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut CallExpression,
        is_tailcall: bool,
    ) {
        let mut scope = ImplementationVisitor_StackScope::new(this);
        let _scope = rt::guard(&raw mut scope);
        if op_eq_i8_char_traits_i8_allocator_i8(&raw const (*(*(*expr).callee).name).value, c"&".as_ptr())
            && vector_Expression_ptr::size(&raw const (*expr).arguments) == 1
        {
            let loc_expr = LocationExpression::DynamicCast(*vector_Expression_ptr::op_index(
                &raw mut (*expr).arguments,
                0,
            ) as *mut AstNode);
            if !loc_expr.is_null() {
                rt::large!(ref_, LocationReference);
                rt::ok!(Self::GetLocationReference(ref_, this, loc_expr as *mut Expression));
                let _ref = rt::guard(ref_);
                if LocationReference::IsHeapReference(ref_) {
                    {
                        rt::temp!(t_1, VisitResult);
                        rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut scope, {
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                t_1.p(),
                                LocationReference::heap_reference(ref_),
                            );
                            t_1.live()
                        }));
                    }
                    return;
                }
                if LocationReference::IsHeapSlice(ref_) {
                    {
                        rt::temp!(t_2, VisitResult);
                        rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut scope, {
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                t_2.p(),
                                LocationReference::heap_slice(ref_),
                            );
                            t_2.live()
                        }));
                    }
                    return;
                }
            }
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_9d5df(
                    c"Unable to create a heap reference.".as_ptr() as *const [i8; 35]
                );
                return rt::nothing();
            };
        }
        let mut arguments = Arguments::new();
        let _arguments = rt::guard(&raw mut arguments);
        let mut name = rt::room!(QualifiedName);
        {
            rt::temp!(t_3, vector_string);
            rt::temp!(t_4, string);
            QualifiedName::ctor_vector_string(
                &raw mut name,
                {
                    vector_string::__Cr_ctor_vector_string_ref_d842b(
                        t_3.p(),
                        &raw const (*(*expr).callee).namespace_qualification,
                    );
                    t_3.live()
                },
                {
                    string::__Cr_ctor_string_ref_366d5(t_4.p(), &raw const (*(*(*expr).callee).name).value);
                    t_4.live()
                },
            );
        }
        let _name = rt::guard(&raw mut name);
        let mut specialization_types = rt::room!(vector_const_Type_ptr);
        rt::ok!(TypeVisitor::ComputeTypeVector(
            &raw mut specialization_types,
            &raw const (*(*expr).callee).generic_arguments
        ));
        let _specialization_types = rt::guard(&raw mut specialization_types);
        let has_template_arguments: bool = !vector_const_Type_ptr::empty(&raw const specialization_types);
        let range_1: *mut vector_Expression_ptr = &raw mut (*expr).arguments;
        for arg in rt::values(vector_Expression_ptr::begin(range_1).__i_, vector_Expression_ptr::end(range_1).__i_) {
            {
                rt::temp!(t_5, VisitResult);
                vector_VisitResult::__Cr_push_back_VisitResult_ref_49d48(&raw mut arguments.parameters.base, {
                    rt::ok!(Self::Visit_Expression_ptr(t_5.p(), this, arg));
                    t_5.live()
                });
            }
        }
        {
            rt::temp!(t_6, vector_Binding_LocalLabel_ptr);
            vector_Binding_LocalLabel_ptr::op_assign(&raw mut arguments.labels, {
                rt::ok!(Self::LabelsFromIdentifiers(t_6.p(), this, &raw const (*expr).labels));
                t_6.live()
            })
        };
        if !has_template_arguments
            && vector_string::__Cr_empty_const_5d452(&raw const name.namespace_qualification)
            && rt::ok!(Self::TryLookupLocalValue(this, &raw const name.name)).to_bool()
        {
            {
                rt::temp!(t_7, VisitResult);
                rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut scope, {
                    rt::ok!(Self::GeneratePointerCall(
                        t_7.p(),
                        this,
                        (*expr).callee as *mut Expression,
                        &raw const arguments,
                        is_tailcall
                    ));
                    t_7.live()
                }));
            }
        } else {
            if GlobalContext::collect_language_server_data() {
                let callable: *mut Callable = {
                    rt::temp!(t_8, vector_Declarable_ptr);
                    rt::ok!(Self::LookupCallable_vector_Declarable_ptr(
                        this,
                        &raw const name,
                        {
                            rt::ok!(Declarations::Lookup(t_8.p(), &raw const name));
                            t_8.live()
                        },
                        &raw const arguments,
                        &raw const specialization_types
                    ))
                };
                LanguageServerData::AddDefinition(
                    (*(*(*expr).callee).name).base.pos,
                    Declarable::IdentifierPosition(callable as *const Declarable),
                );
            }
            if GlobalContext::collect_kythe_data() {
                let callable: *mut Callable = {
                    rt::temp!(t_9, vector_Declarable_ptr);
                    rt::ok!(Self::LookupCallable_vector_Declarable_ptr(
                        this,
                        &raw const name,
                        {
                            rt::ok!(Declarations::Lookup(t_9.p(), &raw const name));
                            t_9.live()
                        },
                        &raw const arguments,
                        &raw const specialization_types
                    ))
                };
                let caller = *ContextualVariable_CurrentCallable_Callable_ptr::Get();
                KytheData::AddCall(caller, (*(*(*expr).callee).name).base.pos, callable);
            }
            if op_eq_i8_char_traits_i8_allocator_i8(&raw const (*(*(*expr).callee).name).value, c"!".as_ptr())
                && vector_VisitResult::size(&raw const arguments.parameters.base) == 1
            {
                Self::PropagateBitfieldMark(
                    this,
                    *vector_Expression_ptr::op_index(&raw mut (*expr).arguments, 0),
                    expr as *const Expression,
                );
            }
            if op_eq_i8_char_traits_i8_allocator_i8(&raw const (*(*(*expr).callee).name).value, c"==".as_ptr())
                && vector_VisitResult::size(&raw const arguments.parameters.base) == 2
            {
                let this_10 = VisitResult::type_(vector_VisitResult::op_index(&raw mut arguments.parameters.base, 0));
                if ((**(this_10 as *const *const Type_vtable)).IsConstexpr)(this_10) {
                    Self::PropagateBitfieldMark(
                        this,
                        *vector_Expression_ptr::op_index(&raw mut (*expr).arguments, 1),
                        expr as *const Expression,
                    );
                } else {
                    let this_11 =
                        VisitResult::type_(vector_VisitResult::op_index(&raw mut arguments.parameters.base, 1));
                    if ((**(this_11 as *const *const Type_vtable)).IsConstexpr)(this_11) {
                        Self::PropagateBitfieldMark(
                            this,
                            *vector_Expression_ptr::op_index(&raw mut (*expr).arguments, 0),
                            expr as *const Expression,
                        );
                    }
                }
            }
            {
                rt::temp!(t_13, Arguments);
                rt::temp!(t_12, VisitResult);
                rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut scope, {
                    rt::ok!(Self::GenerateCall_QualifiedName_ref(
                        t_12.p(),
                        this,
                        &raw const name,
                        {
                            Arguments::ctor(t_13.p(), &raw const arguments);
                            t_13.live()
                        },
                        &raw const specialization_types,
                        is_tailcall
                    ));
                    t_12.live()
                }));
            }
        }
    }

    pub unsafe fn Visit_CallMethodExpression_ptr(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut CallMethodExpression,
    ) {
        let mut scope = ImplementationVisitor_StackScope::new(this);
        let _scope = rt::guard(&raw mut scope);
        let mut arguments = Arguments::new();
        let _arguments = rt::guard(&raw mut arguments);
        let mut method_name = rt::room!(string);
        string::__Cr_ctor_string_ref_366d5(&raw mut method_name, &raw const (*(*(*expr).method).name).value);
        let _method_name = rt::guard(&raw mut method_name);
        let mut specialization_types = rt::room!(vector_const_Type_ptr);
        rt::ok!(TypeVisitor::ComputeTypeVector(
            &raw mut specialization_types,
            &raw const (*(*expr).method).generic_arguments
        ));
        let _specialization_types = rt::guard(&raw mut specialization_types);
        rt::large!(target, LocationReference);
        rt::ok!(Self::GetLocationReference(target, this, (*expr).target));
        let _target = rt::guard(target);
        if !LocationReference::IsVariableAccess(target) {
            let mut result = rt::room!(VisitResult);
            rt::ok!(Self::GenerateFetchFromLocation(&raw mut result, this, target));
            let _result = rt::guard(&raw mut result);
            {
                rt::temp!(t_2, VisitResult);
                rt::temp!(t_3, string);
                rt::large_temp!(t_1, LocationReference);
                LocationReference::op_assign(target, {
                    LocationReference::Temporary(
                        t_1.p(),
                        {
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(t_2.p(), &raw const result);
                            t_2.live()
                        },
                        {
                            string::ctor_0(t_3.p(), c"this parameter".as_ptr(), rt::zeroed!(allocator_i8));
                            t_3.live()
                        },
                    );
                    t_1.live()
                })
            };
        }
        let target_type = optional_const_AggregateType_ptr::value_or_mutrtcvoid(
            &mut Type::AggregateSupertype(*optional_const_Type_ptr::__Cr_op_deref_29aad(&mut rt::ok!(
                LocationReference::ReferencedType(target)
            ))),
            &mut std::ptr::null_mut::<rt::c_void>(),
        );
        if target_type.is_null() {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_dd1ac(
                    c"target of method call not a struct or class type".as_ptr() as *const [i8; 49],
                );
                return rt::nothing();
            };
        }
        let range_1: *mut vector_Expression_ptr = &raw mut (*expr).arguments;
        for arg in rt::values(vector_Expression_ptr::begin(range_1).__i_, vector_Expression_ptr::end(range_1).__i_) {
            {
                rt::temp!(t_4, VisitResult);
                vector_VisitResult::__Cr_push_back_VisitResult_ref_49d48(&raw mut arguments.parameters.base, {
                    rt::ok!(Self::Visit_Expression_ptr(t_4.p(), this, arg));
                    t_4.live()
                });
            }
        }
        {
            rt::temp!(t_5, vector_Binding_LocalLabel_ptr);
            vector_Binding_LocalLabel_ptr::op_assign(&raw mut arguments.labels, {
                rt::ok!(Self::LabelsFromIdentifiers(t_5.p(), this, &raw const (*expr).labels));
                t_5.live()
            })
        };
        let mut argument_types = rt::room!(vector_const_Type_ptr);
        VisitResultVector::ComputeTypeVector(&raw mut argument_types, &raw const arguments.parameters);
        let _argument_types = rt::guard(&raw mut argument_types);
        let mut qualified_name = rt::room!(QualifiedName);
        {
            rt::temp!(t_6, string);
            QualifiedName::ctor(&raw mut qualified_name, {
                string::__Cr_ctor_string_ref_366d5(t_6.p(), &raw const method_name);
                t_6.live()
            });
        }
        let _qualified_name = rt::guard(&raw mut qualified_name);
        let callable = rt::ok!(Self::LookupMethod(
            this,
            &raw const method_name,
            target_type,
            &raw const arguments,
            &rt::scoped(vector_const_Type_ptr::new()).0
        )) as *mut Callable;
        if GlobalContext::collect_language_server_data() {
            LanguageServerData::AddDefinition(
                (*(*(*expr).method).name).base.pos,
                Declarable::IdentifierPosition(callable as *const Declarable),
            );
        }
        if GlobalContext::collect_kythe_data() {
            let caller = *ContextualVariable_CurrentCallable_Callable_ptr::Get();
            KytheData::AddCall(caller, (*(*(*expr).method).name).base.pos, callable);
        }
        {
            rt::large_temp!(t_8, optional_LocationReference);
            rt::temp!(t_9, Arguments);
            rt::temp!(t_10, vector_const_Type_ptr);
            rt::temp!(t_7, VisitResult);
            rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut scope, {
                rt::ok!(Self::GenerateCall_Callable_ptr(
                    t_7.p(),
                    this,
                    callable,
                    {
                        optional_LocationReference::ctor_LocationReference_ref_0(t_8.p(), target);
                        t_8.live()
                    },
                    {
                        Arguments::ctor(t_9.p(), &raw const arguments);
                        t_9.live()
                    },
                    {
                        *t_10.p() = vector_const_Type_ptr::new();
                        t_10.live()
                    },
                    false
                ));
                t_7.live()
            }));
        }
    }

    pub unsafe fn Visit_IntrinsicCallExpression_ptr(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut IntrinsicCallExpression,
    ) {
        let mut scope = ImplementationVisitor_StackScope::new(this);
        let _scope = rt::guard(&raw mut scope);
        let mut arguments = Arguments::new();
        let _arguments = rt::guard(&raw mut arguments);
        let mut specialization_types = rt::room!(vector_const_Type_ptr);
        rt::ok!(TypeVisitor::ComputeTypeVector(&raw mut specialization_types, &raw const (*expr).generic_arguments));
        let _specialization_types = rt::guard(&raw mut specialization_types);
        let range_1: *mut vector_Expression_ptr = &raw mut (*expr).arguments;
        for arg in rt::values(vector_Expression_ptr::begin(range_1).__i_, vector_Expression_ptr::end(range_1).__i_) {
            {
                rt::temp!(t_1, VisitResult);
                vector_VisitResult::__Cr_push_back_VisitResult_ref_49d48(&raw mut arguments.parameters.base, {
                    rt::ok!(Self::Visit_Expression_ptr(t_1.p(), this, arg));
                    t_1.live()
                });
            }
        }
        {
            rt::temp!(t_3, string);
            rt::temp!(t_4, Arguments);
            rt::temp!(t_2, VisitResult);
            rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut scope, {
                rt::ok!(Self::GenerateCall(
                    t_2.p(),
                    this,
                    {
                        string::__Cr_ctor_string_ref_366d5(t_3.p(), &raw const (*(*expr).name).value);
                        t_3.live()
                    },
                    {
                        Arguments::ctor(t_4.p(), &raw const arguments);
                        t_4.live()
                    },
                    &raw const specialization_types,
                    false
                ));
                t_2.live()
            }));
        }
    }

    pub unsafe fn GenerateBranch(
        this: *mut Self,
        condition: *const VisitResult,
        true_block: *mut Block,
        false_block: *mut Block,
    ) {
        rt::ok!(CfgAssembler::Branch(Self::assembler(this), true_block, false_block));
    }

    pub unsafe fn GenerateBoolConstant(ret: *mut VisitResult, this: *mut Self, constant: bool) {
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, VisitResult);
            rt::ok!(Self::GenerateImplicitConvert(ret, this, rt::ok!(TypeOracle::GetBoolType()), {
                VisitResult::ctor_Type_ptr_string_ref(t_1.p(), rt::ok!(TypeOracle::GetConstexprBoolType()), {
                    string::ctor_0(
                        t_2.p(),
                        if constant { c"true".as_ptr() } else { c"false".as_ptr() },
                        rt::zeroed!(allocator_i8),
                    );
                    t_2.live()
                });
                t_1.live()
            }));
        }
    }

    pub unsafe fn GenerateExpressionBranch(
        this: *mut Self,
        expression: *mut Expression,
        true_block: *mut Block,
        false_block: *mut Block,
    ) {
        let mut stack_scope = ImplementationVisitor_StackScope::new(this);
        let _stack_scope = rt::guard(&raw mut stack_scope);
        let mut expression_result = rt::room!(VisitResult);
        rt::ok!(Self::Visit_Expression_ptr(&raw mut expression_result, this, expression));
        let _expression_result = rt::guard(&raw mut expression_result);
        {
            rt::temp!(t_3, VisitResult);
            rt::temp!(t_2, VisitResult);
            rt::temp!(t_1, VisitResult);
            VisitResult::torque_op_assign_VisitResult_ref_6850e(&raw mut expression_result, {
                rt::ok!(ImplementationVisitor_StackScope::Yield(t_1.p(), &raw mut stack_scope, {
                    rt::ok!(Self::GenerateImplicitConvert(t_2.p(), this, rt::ok!(TypeOracle::GetBoolType()), {
                        VisitResult::torque_ctor_VisitResult_ref_dcf38(t_3.p(), &raw const expression_result);
                        t_3.live()
                    }));
                    t_2.live()
                }));
                t_1.live()
            })
        };
        rt::ok!(Self::GenerateBranch(this, &raw const expression_result, true_block, false_block));
    }

    pub unsafe fn GenerateImplicitConvert(
        ret: *mut VisitResult,
        this: *mut Self,
        destination_type: *const Type,
        source: *mut VisitResult,
    ) {
        let mut scope = ImplementationVisitor_StackScope::new(this);
        let _scope = rt::guard(&raw mut scope);
        if VisitResult::type_(source) == rt::ok!(TypeOracle::GetNeverType()) {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_ca03d(
                    c"it is not allowed to use a value of type never".as_ptr() as *const [i8; 47],
                );
                return rt::nothing();
            };
        }
        if destination_type == VisitResult::type_(source) {
            {
                rt::temp!(t_1, VisitResult);
                rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut scope, {
                    rt::ok!(Self::GenerateCopy(t_1.p(), this, source));
                    t_1.live()
                }));
            }
            return;
        }
        let mut from = rt::ok!(TypeOracle::ImplicitlyConvertableFrom(destination_type, VisitResult::type_(source)));
        if from.to_bool() {
            {
                rt::temp!(t_3, string);
                rt::temp!(t_6, [VisitResult; 1]);
                rt::temp!(t_4, Arguments);
                let mut t_9 = rt::room!([*const Type; 2]);
                rt::temp!(t_8, vector_const_Type_ptr);
                rt::temp!(t_2, VisitResult);
                rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut scope, {
                    rt::ok!(Self::GenerateCall(
                        t_2.p(),
                        this,
                        {
                            string::ctor_0(t_3.p(), *kFromConstexprMacroName.p(), rt::zeroed!(allocator_i8));
                            t_3.live()
                        },
                        {
                            {
                                let v_5 = t_4.p();
                                VisitResultVector::ctor_initializer_list_VisitResult(
                                    &raw mut (*v_5).parameters,
                                    initializer_list_VisitResult {
                                        __begin_: {
                                            let a_7 = t_6.p() as *mut VisitResult;
                                            VisitResult::torque_ctor_VisitResult_ref_dcf38(a_7, source);
                                            t_6.live()
                                        } as *const VisitResult,
                                        __size_: 1,
                                    },
                                );
                                (*v_5).labels = vector_Binding_LocalLabel_ptr::new();
                            }
                            t_4.live()
                        },
                        {
                            vector_const_Type_ptr::ctor_initializer_list_const_Type_ptr(
                                t_8.p(),
                                initializer_list_const_Type_ptr {
                                    __begin_: {
                                        t_9 = [
                                            destination_type,
                                            *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut from),
                                        ];
                                        &raw const t_9
                                    } as *const *const Type,
                                    __size_: 2,
                                },
                            );
                            t_8.live()
                        },
                        false
                    ));
                    t_2.live()
                }));
            }
        } else if rt::ok!(IsAssignableFrom(destination_type, VisitResult::type_(source))) {
            if !VisitResult::IsOnStack(source) {
                if GlobalContext::output_rust() {
                    {
                        rt::temp!(t_11, string);
                        rt::temp!(t_10, VisitResult);
                        rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut scope, {
                            VisitResult::ctor_Type_ptr_string_ref(t_10.p(), destination_type, {
                                rt::ok!(RustBorder::Convert(
                                    t_11.p(),
                                    destination_type,
                                    VisitResult::type_(source),
                                    VisitResult::constexpr_value(source)
                                ));
                                t_11.live()
                            });
                            t_10.live()
                        }));
                    }
                    return;
                }
                // static_cast constexpr values to the right type, for cases where the
                // C++ conversion is not as implicit as the torque one (in particular,
                // `enum class` to its underlying type).
                {
                    rt::temp!(t_17, string);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, string);
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, string);
                    rt::temp!(t_12, VisitResult);
                    rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut scope, {
                        VisitResult::ctor_Type_ptr_string_ref(t_12.p(), destination_type, {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_13.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                        t_14.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_15.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_3740(
                                                        t_16.p(),
                                                        c"CastIfEnumClass<".as_ptr(),
                                                        {
                                                            rt::ok!(((**(destination_type
                                                                as *const *const Type_vtable))
                                                                .GetConstexprGeneratedTypeName)(
                                                                t_17.p(),
                                                                destination_type
                                                            ));
                                                            t_17.live()
                                                        },
                                                    );
                                                    t_16.live()
                                                },
                                                c">(".as_ptr(),
                                            );
                                            t_15.live()
                                        },
                                        VisitResult::constexpr_value(source),
                                    );
                                    t_14.live()
                                },
                                c")".as_ptr(),
                            );
                            t_13.live()
                        });
                        t_12.live()
                    }));
                }
                return;
            } else {
                VisitResult::SetType(source, destination_type);
                {
                    rt::temp!(t_18, VisitResult);
                    rt::ok!(ImplementationVisitor_StackScope::Yield(ret, &raw mut scope, {
                        rt::ok!(Self::GenerateCopy(t_18.p(), this, source));
                        t_18.live()
                    }));
                }
                return;
            }
        } else {
            rt::large!(s, stringstream);
            stringstream::ctor(s);
            let _s = rt::guard(s);
            let top_type = TopType::DynamicCast(VisitResult::type_(source) as *const TypeBase);
            if !top_type.is_null() {
                {
                    rt::temp!(t_19, string);
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            rt::ok!(op_shl(
                                op_shl_char_traits_i8_i8_ptr(
                                    (s as *mut u8).add(16) as *mut ostream,
                                    c"undefined expression of type ".as_ptr()
                                ),
                                destination_type
                            )),
                            c": the ".as_ptr(),
                        ),
                        {
                            TopType::reason(t_19.p(), top_type);
                            t_19.live()
                        },
                    )
                };
            } else {
                rt::ok!(op_shl(
                    op_shl_char_traits_i8_i8_ptr(
                        rt::ok!(op_shl(
                            op_shl_char_traits_i8_i8_ptr(
                                (s as *mut u8).add(16) as *mut ostream,
                                c"cannot use expression of type ".as_ptr()
                            ),
                            VisitResult::type_(source)
                        )),
                        c" as a value of type ".as_ptr()
                    ),
                    destination_type
                ));
            }
            {
                rt::temp!(t_20, string);
                {
                    ReportError_string({
                        stringstream::str__const(t_20.p(), s);
                        t_20.live()
                    });
                    return rt::nothing();
                }
            }
        }
    }

    pub unsafe fn GenerateLabelGoto(
        this: *mut Self,
        label: *mut LocalLabel,
        mut arguments: optional_StackRange,
    ) -> StackRange {
        rt::ok!(CfgAssembler::Goto_usize(
            Self::assembler(this),
            (*label).block,
            if optional_StackRange::to_bool(&raw const arguments) {
                (*optional_StackRange::op_arrow(&raw mut arguments)).Size()
            } else {
                0
            }
        ))
    }

    pub unsafe fn LabelsFromIdentifiers(
        ret: *mut vector_Binding_LocalLabel_ptr,
        this: *mut Self,
        names: *const vector_Identifier_ptr,
    ) {
        *ret = vector_Binding_LocalLabel_ptr::new();
        let _result = rt::guard(ret);
        vector_Binding_LocalLabel_ptr::reserve(ret, vector_Identifier_ptr::size(names));
        for name in
            rt::each(vector_Identifier_ptr::begin_const(names).__i_, vector_Identifier_ptr::end_const(names).__i_)
        {
            let label = rt::ok!(Self::LookupLabel(this, &raw const (**name).value));
            vector_Binding_LocalLabel_ptr::push_back(ret, &raw const label);
            // Link up labels in "otherwise" part of the call expression with
            // either the label in the signature of the calling macro or the label
            // block ofa surrounding "try".
            if GlobalContext::collect_language_server_data() {
                LanguageServerData::AddDefinition((**name).base.pos, Binding_LocalLabel::declaration_position(label));
            }
        }
        _result.forget();
    }

    pub unsafe fn LowerParameter(
        this: *mut Self,
        type_: *const Type,
        parameter_name: *const string,
        lowered_parameters: *mut Stack_string,
    ) -> StackRange {
        let mut struct_type = Type::StructSupertype(type_);
        if struct_type.to_bool() {
            let mut range = Stack_string::TopRange(lowered_parameters, 0);
            let range_1: *const vector_Field = rt::ok!(AggregateType::fields(
                *optional_const_StructType_ptr::__Cr_op_deref_6ef23(&raw mut struct_type) as *const AggregateType
            ));
            for field in rt::each(vector_Field::begin_const(range_1).__i_, vector_Field::end_const(range_1).__i_) {
                let parameter_range: StackRange = {
                    rt::temp!(t_2, string);
                    rt::temp!(t_1, string);
                    rt::ok!(Self::LowerParameter(
                        this,
                        (*field).name_and_type.type_,
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_1.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                        t_2.p(),
                                        parameter_name,
                                        c".".as_ptr(),
                                    );
                                    t_2.live()
                                },
                                &raw const (*field).name_and_type.name,
                            );
                            t_1.live()
                        },
                        lowered_parameters
                    ))
                };
                StackRange::Extend(&raw mut range, parameter_range);
            }
            range
        } else {
            {
                rt::temp!(t_3, string);
                Stack_string::Push(lowered_parameters, {
                    string::__Cr_ctor_string_ref_366d5(t_3.p(), parameter_name);
                    t_3.live()
                });
            }
            Stack_string::TopRange(lowered_parameters, 1)
        }
    }

    pub unsafe fn LowerLabelParameter(
        this: *mut Self,
        type_: *const Type,
        parameter_name: *const string,
        lowered_parameters: *mut vector_string,
    ) {
        let mut struct_type = Type::StructSupertype(type_);
        if struct_type.to_bool() {
            let range_1: *const vector_Field = rt::ok!(AggregateType::fields(
                *optional_const_StructType_ptr::__Cr_op_deref_6ef23(&raw mut struct_type) as *const AggregateType
            ));
            for field in rt::each(vector_Field::begin_const(range_1).__i_, vector_Field::end_const(range_1).__i_) {
                {
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_1, string);
                    rt::ok!(Self::LowerLabelParameter(
                        this,
                        (*field).name_and_type.type_,
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_1.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                        t_2.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_3.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8(
                                                        t_4.p(),
                                                        c"&((*".as_ptr(),
                                                        parameter_name,
                                                    );
                                                    t_4.live()
                                                },
                                                c").".as_ptr(),
                                            );
                                            t_3.live()
                                        },
                                        &raw const (*field).name_and_type.name,
                                    );
                                    t_2.live()
                                },
                                c")".as_ptr(),
                            );
                            t_1.live()
                        },
                        lowered_parameters
                    ));
                }
            }
        } else {
            vector_string::__Cr_push_back_string_ref_4b0a3(lowered_parameters, parameter_name);
        }
    }

    pub unsafe fn ExternalLabelName(ret: *mut string, this: *mut Self, label_name: *const string) {
        op_add_i8_char_traits_i8_allocator_i8(ret, c"label_".as_ptr(), label_name);
    }

    pub unsafe fn ExternalLabelParameterName(ret: *mut string, this: *mut Self, label_name: *const string, i: usize) {
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                ret,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(t_2.p(), c"label_".as_ptr(), label_name);
                            t_2.live()
                        },
                        c"_parameter_".as_ptr(),
                    );
                    t_1.live()
                },
                {
                    to_string_usize(t_3.p(), i);
                    t_3.live()
                },
            );
        }
    }

    pub unsafe fn ExternalParameterName(ret: *mut string, this: *mut Self, name: *const string) {
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                ret,
                {
                    string::ctor_0(t_1.p(), c"p_".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
                name,
            );
        }
    }
}

pub unsafe fn IsCompatibleSignature(
    sig: *const Signature,
    types: *const vector_const_Type_ptr,
    label_count: usize,
) -> bool {
    let mut i: __wrap_iter_const_Type_ptr_ptr =
        vector_const_Type_ptr::begin_const(&raw const (*sig).parameter_types.types)
            .op_add((*sig).implicit_count as isize);
    if vector_const_Type_ptr::size(&raw const (*sig).parameter_types.types).wrapping_sub((*sig).implicit_count)
        > vector_const_Type_ptr::size(types)
    {
        return false;
    }
    if LabelDeclarationVector::size(&raw const (*sig).labels) != label_count {
        return false;
    }
    for current in
        rt::values(vector_const_Type_ptr::begin_const(types).__i_, vector_const_Type_ptr::end_const(types).__i_)
    {
        let a_2 = vector_const_Type_ptr::end_const(&raw const (*sig).parameter_types.types);
        if op_eq___wrap_iter_const_Type_ptr_ptr_ref(i, a_2) {
            if !(*sig).parameter_types.var_args {
                return false;
            }
            if !rt::ok!(IsAssignableFrom(rt::ok!(TypeOracle::GetObjectType()), current)) {
                return false;
            }
        } else if !rt::ok!(IsAssignableFrom(
            *__wrap_iter_const_Type_ptr_ptr::op_post_inc(&raw mut i, 0).op_deref(),
            current
        )) {
            return false;
        }
    }
    true
}

impl ImplementationVisitor {
    pub unsafe fn GetCatchBlock(this: *mut Self) -> optional_Block_ptr {
        let mut catch_block = optional_Block_ptr::new();
        if {
            rt::temp!(t_1, string);
            rt::ok!(Self::TryLookupLabel(this, {
                string::ctor_0(t_1.p(), *kCatchLabelName.p(), rt::zeroed!(allocator_i8));
                t_1.live()
            }))
            .to_bool()
        } {
            catch_block = optional_Block_ptr::new_Block_ptr_0(CfgAssembler::NewBlock(
                Self::assembler(this),
                &mut rt::scoped(optional_Stack_const_Type_ptr::new(nullopt)).0,
                true,
            ));
        }
        catch_block
    }

    pub unsafe fn GenerateCatchBlock(this: *mut Self, mut catch_block: optional_Block_ptr) {
        if catch_block.to_bool() {
            let mut catch_handler: optional_Binding_LocalLabel_ptr = {
                rt::temp!(t_1, string);
                rt::ok!(Self::TryLookupLabel(this, {
                    string::ctor_0(t_1.p(), *kCatchLabelName.p(), rt::zeroed!(allocator_i8));
                    t_1.live()
                }))
            };
            // Reset the local scopes to prevent the macro calls below from using the
            // current catch handler.
            let mut bindings_managers_scope = rt::room!(ImplementationVisitor_BindingsManagersScope);
            ImplementationVisitor_BindingsManagersScope::ctor(&raw mut bindings_managers_scope);
            let _bindings_managers_scope = rt::guard(&raw mut bindings_managers_scope);
            if rt::ok!(CfgAssembler::CurrentBlockIsComplete(Self::assembler(this))) {
                CfgAssembler::Bind(
                    Self::assembler(this),
                    *optional_Block_ptr::__Cr_op_deref_ed81f(&raw mut catch_block),
                );
                {
                    rt::temp!(t_5, [string; 1]);
                    rt::temp!(t_4, vector_string);
                    rt::temp!(t_7, string);
                    rt::temp!(t_3, QualifiedName);
                    rt::temp!(t_8, Arguments);
                    rt::temp!(t_9, vector_const_Type_ptr);
                    rt::temp!(t_2, VisitResult);
                    rt::ok!(Self::GenerateCall_QualifiedName_ref(
                        t_2.p(),
                        this,
                        {
                            QualifiedName::ctor_vector_string(
                                t_3.p(),
                                {
                                    vector_string::__Cr_ctor_initializer_list_string_bb016(
                                        t_4.p(),
                                        initializer_list_string {
                                            __begin_: {
                                                let a_6 = t_5.p() as *mut string;
                                                string::ctor_0(
                                                    a_6,
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator_i8),
                                                );
                                                t_5.live()
                                            } as *const string,
                                            __size_: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                {
                                    string::ctor_0(
                                        t_7.p(),
                                        c"GetAndResetPendingMessage".as_ptr(),
                                        rt::zeroed!(allocator_i8),
                                    );
                                    t_7.live()
                                },
                            );
                            t_3.live()
                        },
                        {
                            *t_8.p() = Arguments {
                                parameters: VisitResultVector::new(),
                                labels: vector_Binding_LocalLabel_ptr::new(),
                            };
                            t_8.live()
                        },
                        {
                            *t_9.p() = vector_const_Type_ptr::new();
                            t_9.live()
                        },
                        false
                    ));
                    t_2.live()
                };
                rt::ok!(CfgAssembler::Goto_usize(
                    Self::assembler(this),
                    (**optional_Binding_LocalLabel_ptr::op_deref(&raw mut catch_handler)).base.block,
                    2
                ));
            } else {
                let mut temp = rt::room!(CfgAssemblerScopedTemporaryBlock);
                CfgAssemblerScopedTemporaryBlock::ctor(
                    &raw mut temp,
                    Self::assembler(this),
                    *optional_Block_ptr::__Cr_op_deref_ed81f(&raw mut catch_block),
                );
                let _temp = rt::guard(&raw mut temp);
                {
                    rt::temp!(t_13, [string; 1]);
                    rt::temp!(t_12, vector_string);
                    rt::temp!(t_15, string);
                    rt::temp!(t_11, QualifiedName);
                    rt::temp!(t_16, Arguments);
                    rt::temp!(t_17, vector_const_Type_ptr);
                    rt::temp!(t_10, VisitResult);
                    rt::ok!(Self::GenerateCall_QualifiedName_ref(
                        t_10.p(),
                        this,
                        {
                            QualifiedName::ctor_vector_string(
                                t_11.p(),
                                {
                                    vector_string::__Cr_ctor_initializer_list_string_bb016(
                                        t_12.p(),
                                        initializer_list_string {
                                            __begin_: {
                                                let a_14 = t_13.p() as *mut string;
                                                string::ctor_0(
                                                    a_14,
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator_i8),
                                                );
                                                t_13.live()
                                            } as *const string,
                                            __size_: 1,
                                        },
                                    );
                                    t_12.live()
                                },
                                {
                                    string::ctor_0(
                                        t_15.p(),
                                        c"GetAndResetPendingMessage".as_ptr(),
                                        rt::zeroed!(allocator_i8),
                                    );
                                    t_15.live()
                                },
                            );
                            t_11.live()
                        },
                        {
                            *t_16.p() = Arguments {
                                parameters: VisitResultVector::new(),
                                labels: vector_Binding_LocalLabel_ptr::new(),
                            };
                            t_16.live()
                        },
                        {
                            *t_17.p() = vector_const_Type_ptr::new();
                            t_17.live()
                        },
                        false
                    ));
                    t_10.live()
                };
                rt::ok!(CfgAssembler::Goto_usize(
                    Self::assembler(this),
                    (**optional_Binding_LocalLabel_ptr::op_deref(&raw mut catch_handler)).base.block,
                    2
                ));
            }
        }
    }

    pub unsafe fn VisitAllDeclarables(this: *mut Self) {
        let mut current_callable = rt::room!(ContextualVariable_CurrentCallable_Callable_ptr_Scope);
        ContextualVariable_CurrentCallable_Callable_ptr_Scope::ctor_mutrtcvoid(
            &raw mut current_callable,
            &mut std::ptr::null_mut::<rt::c_void>(),
        );
        let _current_callable = rt::guard(&raw mut current_callable);
        let all_declarables: *const vector_unique_ptr_Declarable = GlobalContext::AllDeclarables();
        // This has to be an index-based loop because all_declarables can be extended
        // during the loop.
        let mut i: usize = 0;
        while i < vector_unique_ptr_Declarable::size(all_declarables) {
            'tried: {
                'caught: {
                    rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
                    rt::ok!(
                        Self::Visit_Declarable_ptr(
                            this,
                            (*vector_unique_ptr_Declarable::op_index(all_declarables, i)).get(),
                            optional_SourceId::new()
                        ),
                        break 'caught
                    );
                    break 'tried;
                }
                if let Some(caught) =
                    rt::caught::<TorqueAbortCompilation>(c"N2v88internal6torque22TorqueAbortCompilationE")
                {
                    break 'tried;
                }
                return rt::nothing();
            }
            i = i.wrapping_add(1);
        }
        if GlobalContext::output_rust() {
            return;
        }
        // Do the same for macros which generate C++ debug code.
        // The set of macros is the same as C++ macros.
        (*this).output_type_ = output_type::kCCDebug;
        let cc_debug_macros: *const vector_pair_TorqueMacro_ptr_SourceId = GlobalContext::AllMacrosForCCDebugOutput();
        let mut i: usize = 0;
        while i < vector_pair_TorqueMacro_ptr_SourceId::size(cc_debug_macros) {
            'tried: {
                'caught: {
                    rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
                    rt::ok!(
                        Self::Visit_Declarable_ptr(
                            this,
                            (*vector_pair_TorqueMacro_ptr_SourceId::op_index(cc_debug_macros, i)).first
                                as *mut Declarable,
                            optional_SourceId::new_SourceId_ref_0(
                                (*vector_pair_TorqueMacro_ptr_SourceId::op_index(cc_debug_macros, i)).second
                            )
                        ),
                        break 'caught
                    );
                    break 'tried;
                }
                if let Some(caught_2) =
                    rt::caught::<TorqueAbortCompilation>(c"N2v88internal6torque22TorqueAbortCompilationE")
                {
                    break 'tried;
                }
                return rt::nothing();
            }
            i = i.wrapping_add(1);
        }
        (*this).output_type_ = output_type::kCSA;
    }

    pub unsafe fn Visit_Declarable_ptr(this: *mut Self, declarable: *mut Declarable, mut file: optional_SourceId) {
        let mut current_scope = rt::room!(ContextualVariable_CurrentScope_Scope_ptr_Scope);
        ContextualVariable_CurrentScope_Scope_ptr_Scope::ctor_Scope_ptr(
            &raw mut current_scope,
            Declarable::ParentScope(declarable),
        );
        let _current_scope = rt::guard(&raw mut current_scope);
        let mut current_source_position = rt::room!(ContextualVariable_e4cb_Scope);
        ContextualVariable_e4cb_Scope::ctor_SourcePosition(
            &raw mut current_source_position,
            &mut Declarable::Position(declarable),
        );
        let _current_source_position = rt::guard(&raw mut current_source_position);
        let mut current_file_streams = rt::room!(ContextualVariable_5d6f_Scope);
        ContextualVariable_5d6f_Scope::ctor_PerFileStreams_ptr(
            &raw mut current_file_streams,
            GlobalContext::GeneratedPerFile(if file.to_bool() {
                *optional_SourceId::op_deref(&raw mut file)
            } else {
                Declarable::Position(declarable).source
            }),
        );
        let _current_file_streams = rt::guard(&raw mut current_file_streams);
        let callable = Callable::DynamicCast(declarable);
        if !callable.is_null() {
            if !Callable::ShouldGenerateExternalCode(callable, (*this).output_type_) {
                *ContextualVariable_5d6f::Get() = std::ptr::null_mut::<GlobalContext_PerFileStreams>();
            }
        }
        match Declarable::kind(declarable) {
            Declarable::kExternMacro => {}
            Declarable::kTorqueMacro => {
                rt::ok!(Self::Visit_TorqueMacro_ptr(this, TorqueMacro::cast(declarable)));
            }
            Declarable::kMethod => {
                rt::ok!(Self::Visit(this, Method::cast(declarable)));
            }
            Declarable::kBuiltin => {
                rt::ok!(Self::Visit_Builtin_ptr(this, Builtin::cast(declarable)));
            }
            Declarable::kTypeAlias => {
                rt::ok!(Self::Visit_TypeAlias_ptr(this, TypeAlias::cast(declarable)));
            }
            Declarable::kNamespaceConstant => {
                rt::ok!(Self::Visit_NamespaceConstant_ptr(this, NamespaceConstant::cast(declarable)));
            }
            Declarable::kRuntimeFunction
            | Declarable::kIntrinsic
            | Declarable::kExternConstant
            | Declarable::kNamespace
            | Declarable::kGenericCallable
            | Declarable::kGenericType => {}
            _ => {}
        }
    }
}

pub unsafe fn MachineTypeString(ret: *mut string, type_: *const Type) {
    if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetSmiType())) {
        string::ctor_0(ret, c"MachineType::TaggedSigned()".as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetHeapObjectType())) {
        string::ctor_0(ret, c"MachineType::TaggedPointer()".as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetTaggedType())) {
        string::ctor_0(ret, c"MachineType::AnyTagged()".as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    {
        rt::temp!(t_2, string);
        rt::temp!(t_1, string);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            ret,
            {
                op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"MachineTypeOf<".as_ptr(), {
                    rt::ok!(Type::GetGeneratedTNodeTypeName(t_2.p(), type_));
                    t_2.live()
                });
                t_1.live()
            },
            c">::value".as_ptr(),
        );
    }
}

impl ImplementationVisitor {
    pub unsafe fn GenerateBuiltinDefinitionsAndInterfaceDescriptors(this: *mut Self, output_directory: *const string) {
        rt::large!(builtin_definitions, stringstream);
        stringstream::ctor(builtin_definitions);
        let _builtin_definitions = rt::guard(builtin_definitions);
        let mut builtin_definitions_file_name = rt::room!(string);
        string::ctor_0(
            &raw mut builtin_definitions_file_name,
            c"builtin-definitions.h".as_ptr(),
            rt::zeroed!(allocator_i8),
        );
        let _builtin_definitions_file_name = rt::guard(&raw mut builtin_definitions_file_name);
        // This file contains plain interface descriptor definitions and has to be
        // included in the middle of interface-descriptors.h. Thus it is not a normal
        // header file and uses the .inc suffix instead of the .h suffix.
        rt::large!(interface_descriptors, stringstream);
        stringstream::ctor(interface_descriptors);
        let _interface_descriptors = rt::guard(interface_descriptors);
        let mut interface_descriptors_file_name = rt::room!(string);
        string::ctor_0(
            &raw mut interface_descriptors_file_name,
            c"interface-descriptors.inc".as_ptr(),
            rt::zeroed!(allocator_i8),
        );
        let _interface_descriptors_file_name = rt::guard(&raw mut interface_descriptors_file_name);
        {
            let mut builtin_definitions_include_guard = rt::room!(IncludeGuardScope);
            {
                rt::temp!(t_1, string);
                IncludeGuardScope::ctor(
                    &raw mut builtin_definitions_include_guard,
                    (builtin_definitions as *mut u8).add(16) as *mut ostream,
                    {
                        string::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const builtin_definitions_file_name);
                        t_1.live()
                    },
                );
            }
            let _builtin_definitions_include_guard = rt::guard(&raw mut builtin_definitions_include_guard);
            op_shl_char_traits_i8_i8_ptr(
                (builtin_definitions as *mut u8).add(16) as *mut ostream,
                c"\n#define BUILTIN_LIST_FROM_TORQUE(CPP, TFJ_TSA, TFJ, TFC_TSA, TFC, TFS, TFH, ASM) \\\n".as_ptr(),
            );
            let range_1: *const vector_unique_ptr_Declarable = GlobalContext::AllDeclarables();
            for declarable in rt::each(
                vector_unique_ptr_Declarable::begin(range_1).__i_,
                vector_unique_ptr_Declarable::end_const(range_1).__i_,
            ) {
                let builtin = Builtin::DynamicCast((*declarable).get());
                if builtin.is_null() || Callable::IsExternal(builtin as *const Callable) {
                    continue;
                }
                if Builtin::IsStub(builtin) {
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    (builtin_definitions as *mut u8).add(16) as *mut ostream,
                                    c"TFC(".as_ptr(),
                                ),
                                Callable::ExternalName(builtin as *const Callable),
                            ),
                            c", ".as_ptr(),
                        ),
                        Callable::ExternalName(builtin as *const Callable),
                    );
                    if !Builtin::HasCustomInterfaceDescriptor(builtin) {
                        let mut descriptor_name = rt::room!(string);
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                            &raw mut descriptor_name,
                            Callable::ExternalName(builtin as *const Callable),
                            c"Descriptor".as_ptr(),
                        );
                        let _descriptor_name = rt::guard(&raw mut descriptor_name);
                        let has_context_parameter =
                            rt::ok!(Signature::HasContextParameter(Callable::signature(builtin as *const Callable)));
                        let kFirstNonContextParameter = if has_context_parameter { 1i32 } else { 0i32 } as usize;
                        let mut return_types = rt::room!(vector_const_Type_ptr);
                        rt::ok!(LowerType(
                            &raw mut return_types,
                            (*Callable::signature(builtin as *const Callable)).return_type
                        ));
                        let _return_types = rt::guard(&raw mut return_types);
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            (interface_descriptors as *mut u8).add(16) as *mut ostream,
                                            c"class ".as_ptr(),
                                        ),
                                        &raw const descriptor_name,
                                    ),
                                    c" : public StaticCallInterfaceDescriptor<".as_ptr(),
                                ),
                                &raw const descriptor_name,
                            ),
                            c"> {\n".as_ptr(),
                        );
                        op_shl_char_traits_i8_i8_ptr(
                            (interface_descriptors as *mut u8).add(16) as *mut ostream,
                            c" public:\n".as_ptr(),
                        );
                        // Currently, no torque-defined builtins are directly exposed to
                        // objects inside the sandbox via the code pointer table.
                        op_shl_char_traits_i8_i8_ptr(
                            (interface_descriptors as *mut u8).add(16) as *mut ostream,
                            c"  INTERNAL_DESCRIPTOR()\n".as_ptr(),
                        );
                        op_shl_char_traits_i8_i8_ptr(
                            (interface_descriptors as *mut u8).add(16) as *mut ostream,
                            c"  SANDBOXING_MODE(kSandboxed)\n".as_ptr(),
                        );
                        if has_context_parameter {
                            op_shl_char_traits_i8_i8_ptr(
                                (interface_descriptors as *mut u8).add(16) as *mut ostream,
                                c"  DEFINE_RESULT_AND_PARAMETERS(".as_ptr(),
                            );
                        } else {
                            op_shl_char_traits_i8_i8_ptr(
                                (interface_descriptors as *mut u8).add(16) as *mut ostream,
                                c"  DEFINE_RESULT_AND_PARAMETERS_NO_CONTEXT(".as_ptr(),
                            );
                        }
                        ostream::op_shl_usize(
                            (interface_descriptors as *mut u8).add(16) as *mut ostream,
                            vector_const_Type_ptr::size(&raw const return_types),
                        );
                        let mut i = kFirstNonContextParameter;
                        while i < vector_Identifier_ptr::size(Callable::parameter_names(builtin as *const Callable)) {
                            let parameter = *vector_Identifier_ptr::op_index_const(
                                Callable::parameter_names(builtin as *const Callable),
                                i,
                            );
                            {
                                rt::temp!(t_2, string);
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        (interface_descriptors as *mut u8).add(16) as *mut ostream,
                                        c", k".as_ptr(),
                                    ),
                                    {
                                        CamelifyString(t_2.p(), &raw const (*parameter).value);
                                        t_2.live()
                                    },
                                )
                            };
                            i = i.wrapping_add(1);
                        }
                        op_shl_char_traits_i8_i8_ptr(
                            (interface_descriptors as *mut u8).add(16) as *mut ostream,
                            c")\n".as_ptr(),
                        );
                        op_shl_char_traits_i8_i8_ptr(
                            (interface_descriptors as *mut u8).add(16) as *mut ostream,
                            c"  DEFINE_RESULT_AND_PARAMETER_TYPES(".as_ptr(),
                        );
                        rt::ok!(PrintCommaSeparatedList_fn_ref_vector_const_Type_ptr(
                            (interface_descriptors as *mut u8).add(16) as *mut ostream,
                            &raw const return_types,
                            Some(MachineTypeString)
                        ));
                        let mut is_first = vector_const_Type_ptr::empty(&raw const return_types);
                        let mut i = kFirstNonContextParameter;
                        while i < vector_Identifier_ptr::size(Callable::parameter_names(builtin as *const Callable)) {
                            let type_ = *vector_const_Type_ptr::op_index_const(
                                &raw const (*Callable::signature(builtin as *const Callable)).parameter_types.types,
                                i,
                            );
                            {
                                rt::temp!(t_3, string);
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        (interface_descriptors as *mut u8).add(16) as *mut ostream,
                                        if is_first { rt::EMPTY.as_ptr() } else { c", ".as_ptr() },
                                    ),
                                    {
                                        rt::ok!(MachineTypeString(t_3.p(), type_));
                                        t_3.live()
                                    },
                                )
                            };
                            is_first = false;
                            i = i.wrapping_add(1);
                        }
                        op_shl_char_traits_i8_i8_ptr(
                            (interface_descriptors as *mut u8).add(16) as *mut ostream,
                            c")\n".as_ptr(),
                        );
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    (interface_descriptors as *mut u8).add(16) as *mut ostream,
                                    c"  DECLARE_DEFAULT_DESCRIPTOR(".as_ptr(),
                                ),
                                &raw const descriptor_name,
                            ),
                            c")\n".as_ptr(),
                        );
                        op_shl_char_traits_i8_i8_ptr(
                            (interface_descriptors as *mut u8).add(16) as *mut ostream,
                            c"};\n\n".as_ptr(),
                        );
                    }
                } else {
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            (builtin_definitions as *mut u8).add(16) as *mut ostream,
                            c"TFJ(".as_ptr(),
                        ),
                        Callable::ExternalName(builtin as *const Callable),
                    );
                    if Builtin::IsVarArgsJavaScript(builtin) {
                        op_shl_char_traits_i8_i8_ptr(
                            (builtin_definitions as *mut u8).add(16) as *mut ostream,
                            c", kDontAdaptArgumentsSentinel".as_ptr(),
                        );
                    } else {
                        // FixedArg javascript builtins need to offer the parameter
                        // count.
                        let parameter_count =
                            Signature::ExplicitCount(Callable::signature(builtin as *const Callable)) as i32;
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr(
                                    (builtin_definitions as *mut u8).add(16) as *mut ostream,
                                    c", JSParameterCount(".as_ptr(),
                                ),
                                parameter_count,
                            ),
                            c")".as_ptr(),
                        );
                        // And the receiver is explicitly declared.
                        op_shl_char_traits_i8_i8_ptr(
                            (builtin_definitions as *mut u8).add(16) as *mut ostream,
                            c", kReceiver".as_ptr(),
                        );
                        let mut i = (*Callable::signature(builtin as *const Callable)).implicit_count;
                        while i < vector_Identifier_ptr::size(Callable::parameter_names(builtin as *const Callable)) {
                            let parameter = *vector_Identifier_ptr::op_index_const(
                                Callable::parameter_names(builtin as *const Callable),
                                i,
                            );
                            {
                                rt::temp!(t_4, string);
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        (builtin_definitions as *mut u8).add(16) as *mut ostream,
                                        c", k".as_ptr(),
                                    ),
                                    {
                                        CamelifyString(t_4.p(), &raw const (*parameter).value);
                                        t_4.live()
                                    },
                                )
                            };
                            i = i.wrapping_add(1);
                        }
                    }
                }
                op_shl_char_traits_i8_i8_ptr(
                    (builtin_definitions as *mut u8).add(16) as *mut ostream,
                    c") \\\n".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr((builtin_definitions as *mut u8).add(16) as *mut ostream, c"\n".as_ptr());
            op_shl_char_traits_i8_i8_ptr(
                (builtin_definitions as *mut u8).add(16) as *mut ostream,
                c"#define TORQUE_FUNCTION_POINTER_TYPE_TO_BUILTIN_MAP(V) \\\n".as_ptr(),
            );
            let range_2: *const vector_const_BuiltinPointerType_ptr = TypeOracle::AllBuiltinPointerTypes();
            for type_ in rt::values(
                vector_const_BuiltinPointerType_ptr::begin(range_2).__i_,
                vector_const_BuiltinPointerType_ptr::end_const(range_2).__i_,
            ) {
                let example_builtin = Declarations::FindSomeInternalBuiltinWithType(type_);
                if example_builtin.is_null() {
                    let mut current_source_position = rt::room!(ContextualVariable_e4cb_Scope);
                    ContextualVariable_e4cb_Scope::ctor_SourcePosition(
                        &raw mut current_source_position,
                        &mut SourcePosition {
                            source: *ContextualVariable_CurrentSourceFile_SourceId::Get(),
                            start: LineAndColumn::Invalid(),
                            end: LineAndColumn::Invalid(),
                        },
                    );
                    let _current_source_position = rt::guard(&raw mut current_source_position);
                    {
                        ReportError_i8_array_ref_61e3(
                            c"unable to find any builtin with type \"".as_ptr() as *const [i8; 39],
                            type_,
                            c"\"".as_ptr() as *const [i8; 2],
                        );
                        return rt::nothing();
                    };
                }
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_usize(
                                op_shl_char_traits_i8_i8_ptr(
                                    (builtin_definitions as *mut u8).add(16) as *mut ostream,
                                    c"  V(".as_ptr(),
                                ),
                                BuiltinPointerType::function_pointer_type_id(type_),
                            ),
                            c",".as_ptr(),
                        ),
                        Callable::ExternalName(example_builtin as *const Callable),
                    ),
                    c")\\\n".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr((builtin_definitions as *mut u8).add(16) as *mut ostream, c"\n".as_ptr());
        }
        {
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            Self::WriteFile(
                this,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_5.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                t_6.p(),
                                output_directory,
                                c"/".as_ptr(),
                            );
                            t_6.live()
                        },
                        &raw const builtin_definitions_file_name,
                    );
                    t_5.live()
                },
                {
                    stringstream::str__const(t_7.p(), builtin_definitions);
                    t_7.live()
                },
            );
        }
        {
            rt::temp!(t_9, string);
            rt::temp!(t_8, string);
            rt::temp!(t_10, string);
            Self::WriteFile(
                this,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_8.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                t_9.p(),
                                output_directory,
                                c"/".as_ptr(),
                            );
                            t_9.live()
                        },
                        &raw const interface_descriptors_file_name,
                    );
                    t_8.live()
                },
                {
                    stringstream::str__const(t_10.p(), interface_descriptors);
                    t_10.live()
                },
            );
        }
    }
}

pub type FieldSectionType = u32;
pub mod field_section_type {
    pub const kNoSection: u32 = 0;
    pub const kWeakSection: u32 = 1 << 0;
    pub const kStrongSection: u32 = 2 << 0;
    pub const kScalarSection: u32 = 3 << 0;
}

pub unsafe fn IsPointerSection(type_: FieldSectionType) -> bool {
    type_ == field_section_type::kWeakSection || type_ == field_section_type::kStrongSection
}

pub unsafe fn ToString(ret: *mut string, type_: FieldSectionType) {
    match type_ {
        field_section_type::kNoSection => {
            string::ctor_0(ret, c"NoSection".as_ptr(), rt::zeroed!(allocator_i8));
            return;
        }
        field_section_type::kWeakSection => {
            string::ctor_0(ret, c"WeakFields".as_ptr(), rt::zeroed!(allocator_i8));
            return;
        }
        field_section_type::kStrongSection => {
            string::ctor_0(ret, c"StrongFields".as_ptr(), rt::zeroed!(allocator_i8));
            return;
        }
        field_section_type::kScalarSection => {
            string::ctor_0(ret, c"ScalarFields".as_ptr(), rt::zeroed!(allocator_i8));
            return;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub static FieldOffsetsGenerator_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal6torque12_GLOBAL__N_121FieldOffsetsGeneratorE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldOffsetsGenerator_vtable {
    pub WriteField: unsafe fn(*mut FieldOffsetsGenerator, *const Field, *const string),
    pub WriteFieldOffsetGetter: unsafe fn(*mut FieldOffsetsGenerator, *const Field),
    pub WriteMarker: unsafe fn(*mut FieldOffsetsGenerator, *const string),
    pub destroy: unsafe fn(*mut FieldOffsetsGenerator),
    pub delete: unsafe fn(*mut FieldOffsetsGenerator),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldOffsetsGenerator {
    pub vptr: *const rt::Table,
    pub type_: *const ClassType,
    pub current_section_: FieldSectionType,
    pub completed_sections_: FieldSections,
    pub is_finished_: bool,
    pub header_size_emitted_: bool,
}

impl rt::Destroy for FieldOffsetsGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut FieldOffsetsGenerator) { FieldOffsetsGenerator::dtor(this) }
}

pub static FieldOffsetsGenerator_VTABLE: rt::Const<(rt::VTable<FieldOffsetsGenerator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: FieldOffsetsGenerator_TYPE_INFO.p(),
        slots: FieldOffsetsGenerator_vtable {
            WriteField: |p0, p1, p2| rt::pure_virtual(),
            WriteFieldOffsetGetter: |p0, p1| rt::pure_virtual(),
            WriteMarker: |p0, p1| rt::pure_virtual(),
            destroy: FieldOffsetsGenerator::dtor,
            delete: |p0| unsafe {
                FieldOffsetsGenerator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl FieldOffsetsGenerator {
    #[inline]
    pub unsafe fn new(type_: *const ClassType) -> Self {
        Self {
            vptr: &raw const FieldOffsetsGenerator_VTABLE.0.0.slots as *const rt::Table,
            type_,
            current_section_: field_section_type::kNoSection,
            completed_sections_: FieldSections::new_FieldSectionType(field_section_type::kNoSection),
            is_finished_: false,
            header_size_emitted_: false,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const FieldOffsetsGenerator_VTABLE.0.0.slots as *const rt::Table;
        rt::check!((*this).is_finished_, V8_Fatal, c"is_finished_");
    }

    #[inline]
    pub unsafe fn RecordOffsetFor(this: *mut Self, f: *const Field) {
        rt::check!(!(*this).is_finished_, V8_Fatal, c"!is_finished_");
        rt::ok!(Self::UpdateSection(this, f));
        // Emit kHeaderSize before any indexed field.
        if __optional_storage_base_ClassFieldIndexInfo::has_value(&raw const (*f).index.base.base.base.base.base)
            && !(*this).header_size_emitted_
        {
            {
                rt::temp!(t_1, string);
                ClassFieldOffsetGenerator::WriteMarker(this as *mut ClassFieldOffsetGenerator, {
                    string::ctor_0(t_1.p(), c"kHeaderSize".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
            (*this).header_size_emitted_ = true;
        }
        // For variable-indexed fields we don't know statically how much space the
        // field takes, so report it as zero. For constant-indexed fields with a
        // literal length (e.g. padding[5]) we can compute the size as the literal
        // multiplied by the element size.
        let mut size_string = rt::room!(string);
        string::ctor_0(&raw mut size_string, c"0".as_ptr(), rt::zeroed!(allocator_i8));
        let _size_string = rt::guard(&raw mut size_string);
        if !__optional_storage_base_ClassFieldIndexInfo::has_value(&raw const (*f).index.base.base.base.base.base) {
            let mut field_size: usize = 0;
            {
                rt::temp!(t_2, tuple_usize_string);
                rt::ok!(Field::GetFieldSizeInformation(t_2.p(), f));
                let a_3 = t_2.live();
                tuple_usize_ref_string_ref::op_assign_usize_string_0(
                    &mut tie_usize_string(&raw mut field_size, &raw mut size_string),
                    a_3,
                )
            };
        } else if (*f).index_is_constant {
            let literal = IntegerLiteralExpression::DynamicCast(
                (*optional_ClassFieldIndexInfo::op_arrow_const(&raw const (*f).index)).expr as *mut AstNode,
            );
            if !literal.is_null() {
                let mut count: optional_i32 = (*literal).value.TryTo_i32();
                if count.__Cr_to_bool_const_2cee0() {
                    let mut element_size: usize = 0;
                    let mut element_size_string = rt::room!(string);
                    string::ctor(&raw mut element_size_string);
                    let _element_size_string = rt::guard(&raw mut element_size_string);
                    {
                        rt::temp!(t_4, tuple_usize_string);
                        rt::ok!(Field::GetFieldSizeInformation(t_4.p(), f));
                        let a_5 = t_4.live();
                        tuple_usize_ref_string_ref::op_assign_usize_string_0(
                            &mut tie_usize_string(&raw mut element_size, &raw mut element_size_string),
                            a_5,
                        )
                    };
                    {
                        rt::temp!(t_10, string);
                        rt::temp!(t_9, string);
                        rt::temp!(t_8, string);
                        rt::temp!(t_7, string);
                        rt::temp!(t_6, string);
                        string::__Cr_op_assign_string_ref_7549b(&raw mut size_string, {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_6.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                        t_7.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_8.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_3740(
                                                        t_9.p(),
                                                        c"(".as_ptr(),
                                                        {
                                                            to_string_i32(
                                                                t_10.p(),
                                                                *optional_i32::__Cr_op_deref_7b6ac(&raw mut count),
                                                            );
                                                            t_10.live()
                                                        },
                                                    );
                                                    t_9.live()
                                                },
                                                c" * ".as_ptr(),
                                            );
                                            t_8.live()
                                        },
                                        &raw const element_size_string,
                                    );
                                    t_7.live()
                                },
                                c")".as_ptr(),
                            );
                            t_6.live()
                        })
                    };
                }
            }
        }
        if (*f).offset.base.base.base.base.base.__Cr_has_value_const_ae4cb() {
            ClassFieldOffsetGenerator::WriteField(this as *mut ClassFieldOffsetGenerator, f, &raw const size_string);
        } else {
            rt::ok!(ClassFieldOffsetGenerator::WriteFieldOffsetGetter(this as *mut ClassFieldOffsetGenerator, f));
        }
    }

    #[inline]
    pub unsafe fn Finish(this: *mut Self) {
        Self::End(this, (*this).current_section_);
        if op_and_FieldSections_ref_FieldSectionType((*this).completed_sections_, field_section_type::kWeakSection)
            .op_lnot()
        {
            Self::Begin(this, field_section_type::kWeakSection);
            Self::End(this, field_section_type::kWeakSection);
        }
        if op_and_FieldSections_ref_FieldSectionType((*this).completed_sections_, field_section_type::kStrongSection)
            .op_lnot()
        {
            Self::Begin(this, field_section_type::kStrongSection);
            Self::End(this, field_section_type::kStrongSection);
        }
        (*this).is_finished_ = true;
        // In the presence of indexed fields, we already emitted kHeaderSize before
        // the indexed field.
        if !ClassType::IsShape((*this).type_) && !(*this).header_size_emitted_ {
            {
                rt::temp!(t_1, string);
                ClassFieldOffsetGenerator::WriteMarker(this as *mut ClassFieldOffsetGenerator, {
                    string::ctor_0(t_1.p(), c"kHeaderSize".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
        if !ClassType::IsAbstract((*this).type_) && rt::ok!(ClassType::HasStaticSize((*this).type_)) {
            {
                rt::temp!(t_2, string);
                ClassFieldOffsetGenerator::WriteMarker(this as *mut ClassFieldOffsetGenerator, {
                    string::ctor_0(t_2.p(), c"kSize".as_ptr(), rt::zeroed!(allocator_i8));
                    t_2.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn GetSectionFor(this: *mut Self, f: *const Field) -> FieldSectionType {
        let field_type = (*f).name_and_type.type_;
        if field_type == rt::ok!(TypeOracle::GetVoidType()) {
            // Allow void type for marker constants of size zero.
            return (*this).current_section_;
        }
        let mut struct_contents =
            Flags_ClassificationFlag_i32::new_ClassificationFlag(struct_type_classification_flag::kEmpty);
        let mut field_as_struct = Type::StructSupertype(field_type);
        if field_as_struct.to_bool() {
            struct_contents = rt::ok!(StructType::ClassifyContents(
                *optional_const_StructType_ptr::__Cr_op_deref_6ef23(&raw mut field_as_struct)
            ));
        }
        if op_and_Flags_ClassificationFlag_i32_ref_Classification(
            struct_contents,
            struct_type_classification_flag::kStrongTagged,
        )
        .to_i32()
            != 0
            && op_and_Flags_ClassificationFlag_i32_ref_Classification(
                struct_contents,
                struct_type_classification_flag::kWeakTagged,
            )
            .to_i32()
                != 0
        {
            // It's okay for a struct to contain both strong and weak data. We'll just
            // treat the whole thing as weak. This is required for DescriptorEntry.
            Flags_ClassificationFlag_i32::op_and_assign(
                &raw mut struct_contents,
                Flags_ClassificationFlag_i32::new_ClassificationFlag(struct_type_classification_flag::kStrongTagged)
                    .op_not(),
            );
        }
        let struct_contains_tagged_fields: bool = op_and_Flags_ClassificationFlag_i32_ref_Classification(
            struct_contents,
            struct_type_classification_flag::kStrongTagged,
        )
        .to_i32()
            != 0
            || op_and_Flags_ClassificationFlag_i32_ref_Classification(
                struct_contents,
                struct_type_classification_flag::kWeakTagged,
            )
            .to_i32()
                != 0;
        if struct_contains_tagged_fields
            && op_and_Flags_ClassificationFlag_i32_ref_Classification(
                struct_contents,
                struct_type_classification_flag::kUntagged,
            )
            .to_i32()
                != 0
        {
            // We can't declare what section a struct goes in if it has multiple
            // categories of data within.
            {
                rt::temp!(t_1, MessageBuilder);
                MessageBuilder::Position(
                    {
                        torque_Error_i8_array_ref_i8_array_ref_80_bc2b4(
                            t_1.p(),
                            c"Classes do not support fields which are structs containing both tagged and untagged data."
                                .as_ptr() as *const [i8; 90],
                        );
                        t_1.live()
                    },
                    (*f).pos,
                )
            };
        }
        if (((**(field_type as *const *const Type_vtable)).IsSubtypeOf)(
            field_type,
            rt::ok!(TypeOracle::GetStrongTaggedType()),
        ) || struct_contents.op_eq(struct_type_classification_flag::kStrongTagged))
            && !(*f).custom_weak_marking
        {
            field_section_type::kStrongSection
        } else if ((**(field_type as *const *const Type_vtable)).IsSubtypeOf)(
            field_type,
            rt::ok!(TypeOracle::GetTaggedType()),
        ) || struct_contains_tagged_fields
        {
            field_section_type::kWeakSection
        } else {
            field_section_type::kScalarSection
        }
    }

    #[inline]
    pub unsafe fn UpdateSection(this: *mut Self, f: *const Field) {
        let type_ = rt::ok!(Self::GetSectionFor(this, f));
        if (*this).current_section_ == type_ {
            return;
        }
        if IsPointerSection(type_) {
            if op_and_FieldSections_ref_FieldSectionType((*this).completed_sections_, type_).to_u32() != 0 {
                rt::large!(s, stringstream);
                stringstream::ctor(s);
                let _s = rt::guard(s);
                {
                    rt::temp!(t_1, string);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_i8_char_traits_i8_allocator_i8(
                                            op_shl_char_traits_i8_i8_ptr(
                                                (s as *mut u8).add(16) as *mut ostream,
                                                c"cannot declare field ".as_ptr(),
                                            ),
                                            &raw const (*f).name_and_type.name,
                                        ),
                                        c" in class ".as_ptr(),
                                    ),
                                    AggregateType::name((*this).type_ as *const AggregateType),
                                ),
                                c", because section ".as_ptr(),
                            ),
                            {
                                ToString(t_1.p(), type_);
                                t_1.live()
                            },
                        ),
                        c" to which it belongs has already been finished.".as_ptr(),
                    )
                };
                {
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, MessageBuilder);
                    MessageBuilder::Position(
                        {
                            Error_string(t_2.p(), {
                                stringstream::str__const(t_3.p(), s);
                                t_3.live()
                            });
                            t_2.live()
                        },
                        (*f).pos,
                    )
                };
            }
        }
        Self::End(this, (*this).current_section_);
        (*this).current_section_ = type_;
        Self::Begin(this, (*this).current_section_);
    }

    #[inline]
    pub unsafe fn Begin(this: *mut Self, type_: FieldSectionType) {
        if !IsPointerSection(type_) {
            return;
        }
        {
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            ClassFieldOffsetGenerator::WriteMarker(this as *mut ClassFieldOffsetGenerator, {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_2.p(), c"kStartOf".as_ptr(), {
                            ToString(t_3.p(), type_);
                            t_3.live()
                        });
                        t_2.live()
                    },
                    c"Offset".as_ptr(),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn End(this: *mut Self, type_: FieldSectionType) {
        if !IsPointerSection(type_) {
            return;
        }
        FieldSections::op_or_assign(&raw mut (*this).completed_sections_, type_);
        {
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            ClassFieldOffsetGenerator::WriteMarker(this as *mut ClassFieldOffsetGenerator, {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_2.p(), c"kEndOf".as_ptr(), {
                            ToString(t_3.p(), type_);
                            t_3.live()
                        });
                        t_2.live()
                    },
                    c"Offset".as_ptr(),
                );
                t_1.live()
            });
        }
    }
}

impl ImplementationVisitor {
    pub unsafe fn GenerateBitFields(this: *mut Self, output_directory: *const string) {
        // Cross-check the hand-written C++ `base::BitField<...>` typedefs named by
        // each `bitfield struct`'s `@cppScope('Class[::Inner]')` annotation against
        // the offsets and widths Torque computes from the .tq decl. All checks live
        // in a single TorqueGeneratedBitFieldAsserts class in bit-field-asserts.cc;
        // classes whose typedefs are private grant it access with a friend
        // declaration. Bitfield structs without @cppScope have no C++ counterpart.
        let file_name: *const i8 = c"bit-field-asserts.cc".as_ptr();
        rt::large!(cc_contents, stringstream);
        stringstream::ctor(cc_contents);
        let _cc_contents = rt::guard(cc_contents);
        {
            let mut headers = rt::room!(set_string);
            set_string::__Cr_ctor_0ca7a(&raw mut headers);
            let _headers = rt::guard(&raw mut headers);
            let range_1: *const vector_unique_ptr_BitFieldStructType = TypeOracle::GetBitFieldStructTypes();
            for type_ in rt::each(
                vector_unique_ptr_BitFieldStructType::begin(range_1).__i_,
                vector_unique_ptr_BitFieldStructType::end_const(range_1).__i_,
            ) {
                if !__optional_storage_base_string::__Cr_has_value_const_f8dab(
                    &raw const (*BitFieldStructType::cpp_scope((*type_).op_arrow())).base.base.base.base.base,
                ) {
                    continue;
                }
                {
                    rt::temp!(t_2, string);
                    rt::temp!(t_1, string);
                    set_string::__Cr_insert_string_ref_7deed(&raw mut headers, {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_1.p(),
                            {
                                rt::ok!(SourceFileMap::PathFromV8RootWithoutExtension(
                                    t_2.p(),
                                    BitFieldStructType::GetPosition((*type_).op_arrow()).source
                                ));
                                t_2.live()
                            },
                            c".h".as_ptr(),
                        );
                        t_1.live()
                    })
                };
            }
            let mut begin_2 = set_string::__Cr_begin_8e8e6(&raw mut headers);
            let end_2 = set_string::__Cr_end_b8ad5(&raw mut headers);
            while op_ne___tree_const_iterator_string_3d7e_ref(begin_2, end_2) {
                let header: *const string =
                    __tree_const_iterator_string_3d7e::__Cr_op_deref_const_bf66b(&raw const begin_2);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            (cc_contents as *mut u8).add(16) as *mut ostream,
                            c"#include \"".as_ptr(),
                        ),
                        header,
                    ),
                    c"\"\n".as_ptr(),
                );
                __tree_const_iterator_string_3d7e::__Cr_op_inc_67b08(&raw mut begin_2);
            }
            op_shl_char_traits_i8_i8_ptr((cc_contents as *mut u8).add(16) as *mut ostream, c"\n".as_ptr());
            let mut cc_namespaces = rt::room!(NamespaceScope);
            {
                rt::temp!(t_3, [string; 2]);
                NamespaceScope::ctor(
                    &raw mut cc_namespaces,
                    (cc_contents as *mut u8).add(16) as *mut ostream,
                    initializer_list_string {
                        __begin_: {
                            {
                                let a_4 = t_3.p() as *mut string;
                                string::ctor_0(a_4, c"v8".as_ptr(), rt::zeroed!(allocator_i8));
                                string::ctor_0(a_4.add(1), c"internal".as_ptr(), rt::zeroed!(allocator_i8));
                            }
                            t_3.live()
                        } as *const string,
                        __size_: 2,
                    },
                );
            }
            let _cc_namespaces = rt::guard(&raw mut cc_namespaces);
            op_shl_char_traits_i8_i8_ptr(
                (cc_contents as *mut u8).add(16) as *mut ostream,
                c"class TorqueGeneratedBitFieldAsserts {\n".as_ptr(),
            );
            let range_3: *const vector_unique_ptr_BitFieldStructType = TypeOracle::GetBitFieldStructTypes();
            for type_ in rt::each(
                vector_unique_ptr_BitFieldStructType::begin(range_3).__i_,
                vector_unique_ptr_BitFieldStructType::end_const(range_3).__i_,
            ) {
                if !__optional_storage_base_string::__Cr_has_value_const_f8dab(
                    &raw const (*BitFieldStructType::cpp_scope((*type_).op_arrow())).base.base.base.base.base,
                ) {
                    continue;
                }
                let scope: *const string =
                    optional_string::__Cr_op_deref_const_e516a(BitFieldStructType::cpp_scope((*type_).op_arrow()));
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::torque::source_positions::op_shl(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    (cc_contents as *mut u8).add(16) as *mut ostream,
                                    c"  // ".as_ptr(),
                                ),
                                BitFieldStructType::name((*type_).op_arrow()),
                            ),
                            c" (".as_ptr(),
                        ),
                        BitFieldStructType::GetPosition((*type_).op_arrow()),
                    ),
                    c")\n".as_ptr(),
                );
                let range_4: *const vector_BitField = BitFieldStructType::fields((*type_).op_arrow());
                for field in rt::each(vector_BitField::begin(range_4).__i_, vector_BitField::end_const(range_4).__i_) {
                    let suffix: *const i8 = if (*field).num_bits == 1 { c"Bit".as_ptr() } else { c"Bits".as_ptr() };
                    let mut symbol = rt::room!(string);
                    {
                        rt::temp!(t_6, string);
                        rt::temp!(t_7, string);
                        rt::temp!(t_5, string);
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            &raw mut symbol,
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                    t_5.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                            t_6.p(),
                                            scope,
                                            c"::".as_ptr(),
                                        );
                                        t_6.live()
                                    },
                                    {
                                        CamelifyString(t_7.p(), &raw const (*field).name_and_type.name);
                                        t_7.live()
                                    },
                                );
                                t_5.live()
                            },
                            suffix,
                        );
                    }
                    let _symbol = rt::guard(&raw mut symbol);
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            ostream::op_shl_i32(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    op_shl_i8_char_traits_i8_allocator_i8(
                                                        op_shl_char_traits_i8_i8_ptr(
                                                            (cc_contents as *mut u8).add(16) as *mut ostream,
                                                            c"  static_assert(".as_ptr(),
                                                        ),
                                                        &raw const symbol,
                                                    ),
                                                    c"::kShift == ".as_ptr(),
                                                ),
                                                (*field).offset,
                                            ),
                                            c");\n".as_ptr(),
                                        ),
                                        c"  static_assert(".as_ptr(),
                                    ),
                                    &raw const symbol,
                                ),
                                c"::kSize == ".as_ptr(),
                            ),
                            (*field).num_bits,
                        ),
                        c");\n".as_ptr(),
                    );
                }
            }
            op_shl_char_traits_i8_i8_ptr((cc_contents as *mut u8).add(16) as *mut ostream, c"};\n".as_ptr());
        }
        {
            rt::temp!(t_9, string);
            rt::temp!(t_8, string);
            rt::temp!(t_10, string);
            Self::WriteFile(
                this,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_8.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                t_9.p(),
                                output_directory,
                                c"/".as_ptr(),
                            );
                            t_9.live()
                        },
                        file_name,
                    );
                    t_8.live()
                },
                {
                    stringstream::str__const(t_10.p(), cc_contents);
                    t_10.live()
                },
            );
        }
    }
}

pub static ClassFieldOffsetGenerator_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque12_GLOBAL__N_125ClassFieldOffsetGeneratorE",
        FieldOffsetsGenerator_TYPE_INFO.p(),
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassFieldOffsetGenerator_vtable {
    pub WriteField: unsafe fn(*mut ClassFieldOffsetGenerator, *const Field, *const string),
    pub WriteFieldOffsetGetter: unsafe fn(*mut ClassFieldOffsetGenerator, *const Field),
    pub WriteMarker: unsafe fn(*mut ClassFieldOffsetGenerator, *const string),
    pub destroy: unsafe fn(*mut ClassFieldOffsetGenerator),
    pub delete: unsafe fn(*mut ClassFieldOffsetGenerator),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassFieldOffsetGenerator {
    pub base: FieldOffsetsGenerator,
    pub hdr_: *mut ostream,
    pub inl_: *mut ostream,
    pub previous_field_end_: string,
    pub gen_name_: string,
    pub for_cpp_object_layout_: bool,
}

impl rt::Destroy for ClassFieldOffsetGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClassFieldOffsetGenerator) { ClassFieldOffsetGenerator::dtor(this) }
}

pub static ClassFieldOffsetGenerator_VTABLE: rt::Const<(rt::VTable<ClassFieldOffsetGenerator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ClassFieldOffsetGenerator_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ClassFieldOffsetGenerator_vtable {
            WriteField: ClassFieldOffsetGenerator::WriteField,
            WriteFieldOffsetGetter: ClassFieldOffsetGenerator::WriteFieldOffsetGetter,
            WriteMarker: ClassFieldOffsetGenerator::WriteMarker,
            destroy: ClassFieldOffsetGenerator::dtor,
            delete: |p0| unsafe {
                ClassFieldOffsetGenerator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ClassFieldOffsetGenerator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ClassFieldOffsetGenerator_VTABLE.0.0.slots as *const rt::Table;
        string::dtor(&raw mut (*this).gen_name_);
        string::dtor(&raw mut (*this).previous_field_end_);
        FieldOffsetsGenerator::dtor(this as *mut FieldOffsetsGenerator);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        header: *mut ostream,
        inline_header: *mut ostream,
        type_: *const ClassType,
        gen_name: *mut string,
        parent: *const ClassType,
        use_templates: bool,
        for_cpp_object_layout: bool,
    ) {
        *(this as *mut FieldOffsetsGenerator) = FieldOffsetsGenerator::new(type_);
        let _part = rt::part(this as *mut FieldOffsetsGenerator);
        (*this).base.vptr = &raw const ClassFieldOffsetGenerator_VTABLE.0.0.slots as *const rt::Table;
        (*this).hdr_ = header;
        (*this).inl_ = inline_header;
        rt::ok!(Self::FirstFieldStart(&raw mut (*this).previous_field_end_, type_, parent, use_templates));
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).gen_name_, gen_name);
        (*this).for_cpp_object_layout_ = for_cpp_object_layout;
    }

    #[inline]
    pub unsafe fn WriteField(this: *mut Self, f: *const Field, size_string: *const string) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::torque::source_positions::op_shl(
                op_shl_char_traits_i8_i8_ptr((*this).hdr_, c"  // ".as_ptr()),
                (*f).pos,
            ),
            c"\n".as_ptr(),
        );
        let mut field = rt::room!(string);
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut field,
                {
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"k".as_ptr(), {
                        CamelifyString(t_2.p(), &raw const (*f).name_and_type.name);
                        t_2.live()
                    });
                    t_1.live()
                },
                c"Offset".as_ptr(),
            );
        }
        let _field = rt::guard(&raw mut field);
        let mut field_end = rt::room!(string);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut field_end,
            &raw const field,
            c"End".as_ptr(),
        );
        let _field_end = rt::guard(&raw mut field_end);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr((*this).hdr_, c"  static constexpr int ".as_ptr()),
                        &raw const field,
                    ),
                    c" = ".as_ptr(),
                ),
                &raw const (*this).previous_field_end_,
            ),
            c";\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr((*this).hdr_, c"  static constexpr int ".as_ptr()),
                                &raw const field_end,
                            ),
                            c" = ".as_ptr(),
                        ),
                        &raw const field,
                    ),
                    c" + ".as_ptr(),
                ),
                size_string,
            ),
            c" - 1;\n".as_ptr(),
        );
        {
            rt::temp!(t_3, string);
            string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).previous_field_end_, {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                    t_3.p(),
                    &raw const field_end,
                    c" + 1".as_ptr(),
                );
                t_3.live()
            })
        };
    }

    #[inline]
    pub unsafe fn WriteFieldOffsetGetter(this: *mut Self, f: *const Field) {
        // Only reached for fields with runtime-computed (conditional-slice)
        // offsets -- e.g. ScopeInfo's `module_variable_count?` or indexed
        // fields whose length is a flag-controlled Smi.
        //
        // For a cpp-layout class the getter Torque would emit here is a
        // method on `TorqueGeneratedFoo<D, P>`, which @cppObjectLayoutDefinition
        // strips. The hand-rolled C++ side provides its own Foo...Offset()
        // accessors (see e.g. ModuleVariableCountOffset in scope-info.cc), so
        // we simply skip emission.
        if (*this).for_cpp_object_layout_ {
            return;
        }
        let mut function_name = rt::room!(string);
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut function_name,
                {
                    CamelifyString(t_1.p(), &raw const (*f).name_and_type.name);
                    t_1.live()
                },
                c"Offset".as_ptr(),
            );
        }
        let _function_name = rt::guard(&raw mut function_name);
        let mut params = rt::room!(vector_TemplateParameter);
        {
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            rt::temp!(t_2, [TemplateParameter; 2]);
            vector_TemplateParameter::ctor_initializer_list_TemplateParameter(
                &raw mut params,
                initializer_list_TemplateParameter {
                    __begin_: {
                        {
                            let a_3 = t_2.p() as *mut TemplateParameter;
                            TemplateParameter::ctor(a_3, {
                                string::ctor_0(t_4.p(), c"D".as_ptr(), rt::zeroed!(allocator_i8));
                                t_4.live()
                            });
                            TemplateParameter::ctor(a_3.add(1), {
                                string::ctor_0(t_5.p(), c"P".as_ptr(), rt::zeroed!(allocator_i8));
                                t_5.live()
                            });
                        }
                        t_2.live()
                    } as *const TemplateParameter,
                    __size_: 2,
                },
            );
        }
        let _params = rt::guard(&raw mut params);
        let mut owner = rt::room!(Class);
        {
            rt::temp!(t_7, vector_TemplateParameter);
            rt::temp!(t_6, string);
            Class::ctor_vector_TemplateParameter(
                &raw mut owner,
                {
                    *t_7.p() = vector_TemplateParameter::new_vector_TemplateParameter_ref(&raw mut params);
                    t_7.live()
                },
                {
                    string::__Cr_ctor_string_ref_366d5(t_6.p(), &raw const (*this).gen_name_);
                    t_6.live()
                },
            );
        }
        let _owner = rt::guard(&raw mut owner);
        rt::large!(getter, Function);
        {
            rt::temp!(t_8, string);
            rt::temp!(t_9, string);
            Function::DefaultGetter(
                getter,
                {
                    string::ctor_0(t_8.p(), c"int".as_ptr(), rt::zeroed!(allocator_i8));
                    t_8.live()
                },
                &raw mut owner,
                {
                    string::__Cr_ctor_string_ref_366d5(t_9.p(), &raw const function_name);
                    t_9.live()
                },
            );
        }
        let _getter = rt::guard(getter);
        Function::PrintDeclaration(getter, (*this).hdr_, Function::kAutomaticIndentation);
        {
            rt::large_temp!(t_10, __Cr_function_fn_43edc);
            rt::ok!(Function::PrintDefinition(
                getter,
                (*this).inl_,
                {
                    __Cr_function_fn_43edc::__Cr_ctor_Lambda_void_Lambda_647_dacea(
                        t_10.p(),
                        ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda { this_: this, f },
                    );
                    t_10.live()
                },
                0
            ));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda {
    pub this_: *mut ClassFieldOffsetGenerator,
    pub f: *const Field,
}

pub static Lambda_TYPE_INFO_39638: rt::Const<rt::TypeInfo> = rt::Const::new(rt::TypeInfo::new(c"ZN2v88internal6torque12_GLOBAL__N_125ClassFieldOffsetGenerator22WriteFieldOffsetGetterERKNS1_5FieldEEUlRNSt4__Cr13basic_ostreamIcNS7_11char_traitsIcEEEEE_"));

impl ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, stream: *mut ostream) {
        // Item 1 in a flattened slice is the offset.
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(stream, c"  return static_cast<int>(std::get<1>(".as_ptr()),
                    {
                        Callable::PrefixNameForCCOutput(t_1.p(), {
                            ClassType::GetSliceMacroName(t_2.p(), (*(*this).this_).base.type_, (*this).f);
                            t_2.live()
                        });
                        t_1.live()
                    },
                ),
                c"(*static_cast<const D*>(this))));\n".as_ptr(),
            )
        };
    }
}

impl ClassFieldOffsetGenerator {
    #[inline]
    pub unsafe fn WriteMarker(this: *mut Self, marker: *const string) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr((*this).hdr_, c"  static constexpr int ".as_ptr()),
                        marker,
                    ),
                    c" = ".as_ptr(),
                ),
                &raw const (*this).previous_field_end_,
            ),
            c";\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn FirstFieldStart(
        ret: *mut string,
        type_: *const ClassType,
        parent: *const ClassType,
        use_templates: bool,
    ) {
        let mut parent_name = rt::room!(string);
        if use_templates {
            string::ctor_0(&raw mut parent_name, c"P".as_ptr(), rt::zeroed!(allocator_i8));
        } else {
            string::__Cr_ctor_string_ref_366d5(
                &raw mut parent_name,
                AggregateType::name(parent as *const AggregateType),
            );
        }
        let _parent_name = rt::guard(&raw mut parent_name);
        if ClassType::IsLayoutDefinedInCpp(type_) {
            if !parent.is_null() {
                let mut packed_size = ResidueClass::SingleValue(&rt::ok!(ClassType::size(parent)));
                if packed_size.__Cr_to_bool_const_6818e() {
                    to_string_usize(ret, *optional_usize::__Cr_op_deref_9e926(&raw mut packed_size));
                    return;
                }
            }
            {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    ret,
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"sizeof(".as_ptr(), &raw const parent_name);
                        t_1.live()
                    },
                    c")".as_ptr(),
                );
            }
            return;
        }
        if !parent.is_null() && ClassType::IsShape(parent) {
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                ret,
                &raw const parent_name,
                c"::kSize".as_ptr(),
            );
            return;
        }
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            ret,
            &raw const parent_name,
            c"::kHeaderSize".as_ptr(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppClassGenerator {
    pub type_: *const ClassType,
    pub name_: string,
    pub gen_name_: string,
    pub impl_: *mut ostream,
}

impl rt::Destroy for CppClassGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppClassGenerator) { CppClassGenerator::dtor(this) }
}

impl CppClassGenerator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).gen_name_);
        string::dtor(&raw mut (*this).name_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, type_: *const ClassType, impl_: *mut ostream) {
        (*this).type_ = type_;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).name_, AggregateType::name(type_ as *const AggregateType));
        op_add_i8_char_traits_i8_allocator_i8(
            &raw mut (*this).gen_name_,
            c"TorqueGenerated".as_ptr(),
            &raw const (*this).name_,
        );
        (*this).impl_ = impl_;
    }

    pub unsafe fn GenerateCppObjectLayoutDefinitionAsserts(this: *mut Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        crate::src::torque::source_positions::op_shl(
                            op_shl_char_traits_i8_i8_ptr((*this).impl_, c"// Definition ".as_ptr()),
                            Self::Position(this),
                        ),
                        c"\n".as_ptr(),
                    ),
                    c"class ".as_ptr(),
                ),
                &raw const (*this).gen_name_,
            ),
            c"Asserts {\n".as_ptr(),
        );
        let mut g = rt::room!(ClassFieldOffsetGenerator);
        {
            rt::temp!(t_1, string);
            rt::ok!(ClassFieldOffsetGenerator::ctor(
                &raw mut g,
                (*this).impl_,
                (*this).impl_,
                (*this).type_,
                {
                    string::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const (*this).gen_name_);
                    t_1.live()
                },
                ClassType::GetSuperClass((*this).type_),
                false,
                true
            ));
        }
        let _g = rt::guard(&raw mut g);
        let mut first_indexed_field_emitted: bool = false;
        let range_1: *const vector_Field = rt::ok!(AggregateType::fields((*this).type_ as *const AggregateType));
        for f in rt::each(vector_Field::begin_const(range_1).__i_, vector_Field::end_const(range_1).__i_) {
            let mut scope = rt::room!(ContextualVariable_e4cb_Scope);
            ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_4172b(
                &raw mut scope,
                &raw const (*f).pos,
            );
            let _scope = rt::guard(&raw mut scope);
            // For cpp-layout classes a single FLEXIBLE_ARRAY_MEMBER represents the
            // first variable-length tail. Subsequent variable-length fields share
            // that tail (with dynamic offsets), so don't attempt to generate their
            // constexpr offsets or verifier static_asserts.
            if __optional_storage_base_ClassFieldIndexInfo::has_value(&raw const (*f).index.base.base.base.base.base)
                && !(*f).index_is_constant
            {
                if first_indexed_field_emitted {
                    continue;
                }
                first_indexed_field_emitted = true;
            }
            rt::ok!(FieldOffsetsGenerator::RecordOffsetFor(&raw mut g.base, f));
        }
        rt::ok!(FieldOffsetsGenerator::Finish(&raw mut g.base));
        op_shl_char_traits_i8_i8_ptr((*this).impl_, c"\n".as_ptr());
        first_indexed_field_emitted = false;
        let range_2: *const vector_Field = rt::ok!(AggregateType::fields((*this).type_ as *const AggregateType));
        for f in rt::each(vector_Field::begin_const(range_2).__i_, vector_Field::end_const(range_2).__i_) {
            // Fields with conditional (runtime-computed) offsets have no Torque-
            // generated kFooOffset constant, so there's nothing to assert against
            // the C++ layout. They are asserted at runtime via DCHECKs in the
            // hand-rolled conditional-slice accessors.
            if !(*f).offset.base.base.base.base.base.__Cr_has_value_const_ae4cb() {
                continue;
            }
            // Struct-typed fields are split into their component members in C++
            // (for example PositionInfo -> position_info_start_,
            // position_info_end_), so there's no single member to take offsetof
            // of.
            if TypeBase::IsStructType((*f).name_and_type.type_ as *const TypeBase) {
                continue;
            }
            let is_indexed: bool =
                __optional_storage_base_ClassFieldIndexInfo::has_value(&raw const (*f).index.base.base.base.base.base)
                    && !(*f).index_is_constant;
            if is_indexed {
                if first_indexed_field_emitted {
                    continue;
                }
                first_indexed_field_emitted = true;
            }
            let mut field_offset = rt::room!(string);
            {
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    &raw mut field_offset,
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_2.p(), c"k".as_ptr(), {
                            CamelifyString(t_3.p(), &raw const (*f).name_and_type.name);
                            t_3.live()
                        });
                        t_2.live()
                    },
                    c"Offset".as_ptr(),
                );
            }
            let _field_offset = rt::guard(&raw mut field_offset);
            let mut cpp_field_offset = rt::room!(string);
            {
                rt::temp!(t_4, string);
                rt::temp!(t_7, string);
                rt::temp!(t_6, string);
                rt::temp!(t_5, string);
                if is_indexed {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        &raw mut cpp_field_offset,
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_4.p(),
                                c"OFFSET_OF_DATA_START(".as_ptr(),
                                &raw const (*this).name_,
                            );
                            t_4.live()
                        },
                        c")".as_ptr(),
                    );
                } else {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        &raw mut cpp_field_offset,
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_5.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_6.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8(
                                                t_7.p(),
                                                c"offsetof(".as_ptr(),
                                                &raw const (*this).name_,
                                            );
                                            t_7.live()
                                        },
                                        c", ".as_ptr(),
                                    );
                                    t_6.live()
                                },
                                &raw const (*f).name_and_type.name,
                            );
                            t_5.live()
                        },
                        c"_)".as_ptr(),
                    );
                }
            }
            let _cpp_field_offset = rt::guard(&raw mut cpp_field_offset);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_i8_char_traits_i8_allocator_i8(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    op_shl_i8_char_traits_i8_allocator_i8(
                                                        op_shl_char_traits_i8_i8_ptr(
                                                            op_shl_i8_char_traits_i8_allocator_i8(
                                                                op_shl_char_traits_i8_i8_ptr(
                                                                    (*this).impl_,
                                                                    c"  static_assert(".as_ptr(),
                                                                ),
                                                                &raw const field_offset,
                                                            ),
                                                            c" == ".as_ptr(),
                                                        ),
                                                        &raw const cpp_field_offset,
                                                    ),
                                                    c",\n".as_ptr(),
                                                ),
                                                c"                \"Value of ".as_ptr(),
                                            ),
                                            &raw const (*this).name_,
                                        ),
                                        c"::".as_ptr(),
                                    ),
                                    &raw const field_offset,
                                ),
                                c" defined in Torque and offset of field ".as_ptr(),
                            ),
                            &raw const (*this).name_,
                        ),
                        c"::".as_ptr(),
                    ),
                    &raw const (*f).name_and_type.name,
                ),
                c" in C++ do not match\");\n".as_ptr(),
            );
        }
        if !ClassType::IsAbstract((*this).type_) && rt::ok!(ClassType::HasStaticSize((*this).type_)) {
            {
                rt::temp!(t_13, string);
                rt::temp!(t_12, string);
                rt::temp!(t_11, string);
                rt::temp!(t_10, string);
                rt::temp!(t_9, string);
                rt::temp!(t_8, string);
                op_shl_i8_char_traits_i8_allocator_i8((*this).impl_, {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_8.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_9.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_10.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                                t_11.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                        t_12.p(),
                                                        {
                                                            op_add_i8_char_traits_i8_allocator_i8(
                                                                t_13.p(),
                                                                c"  static_assert(kSize <= sizeof(".as_ptr(),
                                                                &raw const (*this).name_,
                                                            );
                                                            t_13.live()
                                                        },
                                                        c") && sizeof(".as_ptr(),
                                                    );
                                                    t_12.live()
                                                },
                                                &raw const (*this).name_,
                                            );
                                            t_11.live()
                                        },
                                        c") < kSize + alignof(".as_ptr(),
                                    );
                                    t_10.live()
                                },
                                &raw const (*this).name_,
                            );
                            t_9.live()
                        },
                        c"));\n".as_ptr(),
                    );
                    t_8.live()
                })
            };
        }
        op_shl_char_traits_i8_i8_ptr((*this).impl_, c"};\n\n".as_ptr());
    }

    pub unsafe fn Position(this: *mut Self) -> SourcePosition { ClassType::GetPosition((*this).type_) }
}

impl ImplementationVisitor {
    pub unsafe fn GenerateClassDefinitions(this: *mut Self, output_directory: *const string) {
        rt::large!(forward_declarations, stringstream);
        stringstream::ctor(forward_declarations);
        let _forward_declarations = rt::guard(forward_declarations);
        let mut forward_declarations_filename = rt::room!(string);
        string::ctor_0(
            &raw mut forward_declarations_filename,
            c"class-forward-declarations.h".as_ptr(),
            rt::zeroed!(allocator_i8),
        );
        let _forward_declarations_filename = rt::guard(&raw mut forward_declarations_filename);
        {
            let mut include_guard = rt::room!(IncludeGuardScope);
            {
                rt::temp!(t_1, string);
                IncludeGuardScope::ctor(
                    &raw mut include_guard,
                    (forward_declarations as *mut u8).add(16) as *mut ostream,
                    {
                        string::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const forward_declarations_filename);
                        t_1.live()
                    },
                );
            }
            let _include_guard = rt::guard(&raw mut include_guard);
            let mut forward_declarations_namespaces = rt::room!(NamespaceScope);
            {
                rt::temp!(t_2, [string; 2]);
                NamespaceScope::ctor(
                    &raw mut forward_declarations_namespaces,
                    (forward_declarations as *mut u8).add(16) as *mut ostream,
                    initializer_list_string {
                        __begin_: {
                            {
                                let a_3 = t_2.p() as *mut string;
                                string::ctor_0(a_3, c"v8".as_ptr(), rt::zeroed!(allocator_i8));
                                string::ctor_0(a_3.add(1), c"internal".as_ptr(), rt::zeroed!(allocator_i8));
                            }
                            t_2.live()
                        } as *const string,
                        __size_: 2,
                    },
                );
            }
            let _forward_declarations_namespaces = rt::guard(&raw mut forward_declarations_namespaces);
            // Emit forward declarations. Several class types can share a
            // generated name, and the order TypeOracle creates them in follows
            // type resolution, which is not stable across host platforms. Sort
            // and deduplicate so the file only depends on the set of classes.
            let mut generated_names = rt::room!(set_string);
            set_string::__Cr_ctor_0ca7a(&raw mut generated_names);
            let _generated_names = rt::guard(&raw mut generated_names);
            {
                let mut range_1 = rt::room!(vector_const_ClassType_ptr);
                TypeOracle::GetClasses(&raw mut range_1);
                let ___range3 = rt::guard(&raw mut range_1);
                for type_ in rt::values(
                    vector_const_ClassType_ptr::begin(&raw mut range_1).__i_,
                    vector_const_ClassType_ptr::end(&raw mut range_1).__i_,
                ) {
                    let mut position_activator = rt::room!(ContextualVariable_e4cb_Scope);
                    ContextualVariable_e4cb_Scope::ctor_SourcePosition(
                        &raw mut position_activator,
                        &mut ClassType::GetPosition(type_),
                    );
                    let _position_activator = rt::guard(&raw mut position_activator);
                    {
                        rt::temp!(t_4, string);
                        set_string::__Cr_insert_string_ref_7deed(&raw mut generated_names, {
                            rt::ok!(Type::GetGeneratedTNodeTypeName(t_4.p(), type_ as *const Type));
                            t_4.live()
                        })
                    };
                }
            }
            let mut begin_2 = set_string::__Cr_begin_8e8e6(&raw mut generated_names);
            let end_2 = set_string::__Cr_end_b8ad5(&raw mut generated_names);
            while op_ne___tree_const_iterator_string_3d7e_ref(begin_2, end_2) {
                let name: *const string =
                    __tree_const_iterator_string_3d7e::__Cr_op_deref_const_bf66b(&raw const begin_2);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            (forward_declarations as *mut u8).add(16) as *mut ostream,
                            c"class ".as_ptr(),
                        ),
                        name,
                    ),
                    c";\n".as_ptr(),
                );
                __tree_const_iterator_string_3d7e::__Cr_op_inc_67b08(&raw mut begin_2);
            }
            {
                let mut range_3 = rt::room!(vector_const_ClassType_ptr);
                TypeOracle::GetClasses(&raw mut range_3);
                let ___range3_2 = rt::guard(&raw mut range_3);
                for type_ in rt::values(
                    vector_const_ClassType_ptr::begin(&raw mut range_3).__i_,
                    vector_const_ClassType_ptr::end(&raw mut range_3).__i_,
                ) {
                    let mut position_activator = rt::room!(ContextualVariable_e4cb_Scope);
                    ContextualVariable_e4cb_Scope::ctor_SourcePosition(
                        &raw mut position_activator,
                        &mut ClassType::GetPosition(type_),
                    );
                    let _position_activator_2 = rt::guard(&raw mut position_activator);
                    let streams: *mut GlobalContext_PerFileStreams =
                        GlobalContext::GeneratedPerFile(ClassType::AttributedToFile(type_));
                    let implementation: *mut ostream =
                        (&raw mut (*streams).class_definition_ccfile as *mut u8).add(16) as *mut ostream;
                    if ClassType::ShouldGenerateCppObjectLayoutDefinitionAsserts(type_) {
                        let mut g = rt::room!(CppClassGenerator);
                        CppClassGenerator::ctor(&raw mut g, type_, implementation);
                        let _g = rt::guard(&raw mut g);
                        rt::ok!(CppClassGenerator::GenerateCppObjectLayoutDefinitionAsserts(&raw mut g));
                    }
                }
            }
        }
        {
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            Self::WriteFile(
                this,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_5.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                t_6.p(),
                                output_directory,
                                c"/".as_ptr(),
                            );
                            t_6.live()
                        },
                        &raw const forward_declarations_filename,
                    );
                    t_5.live()
                },
                {
                    stringstream::str__const(t_7.p(), forward_declarations);
                    t_7.live()
                },
            );
        }
    }

    pub unsafe fn GenerateEnumVerifiers(this: *mut Self, output_directory: *const string) {
        let mut file_name = rt::room!(string);
        string::ctor_0(&raw mut file_name, c"enum-verifiers".as_ptr(), rt::zeroed!(allocator_i8));
        let _file_name = rt::guard(&raw mut file_name);
        rt::large!(cc_contents, stringstream);
        stringstream::ctor(cc_contents);
        let _cc_contents = rt::guard(cc_contents);
        {
            op_shl_char_traits_i8_i8_ptr(
                (cc_contents as *mut u8).add(16) as *mut ostream,
                c"#include \"src/compiler/code-assembler.h\"\n".as_ptr(),
            );
            let range_1: *const set_CppInclude = GlobalContext::CppIncludes();
            let mut begin_1 = set_CppInclude::begin(range_1);
            let end_1 = set_CppInclude::end(range_1);
            while op_ne___tree_const_iterator_CppInclude_d6fb_ref(begin_1, end_1) {
                let include: *const CppInclude = __tree_const_iterator_CppInclude_d6fb::op_deref(&raw const begin_1);
                if CppInclude::csa_selected(include) {
                    {
                        rt::temp!(t_1, string);
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    (cc_contents as *mut u8).add(16) as *mut ostream,
                                    c"#include ".as_ptr(),
                                ),
                                {
                                    StringLiteralQuote(t_1.p(), &raw const (*include).include_path);
                                    t_1.live()
                                },
                            ),
                            c"\n".as_ptr(),
                        )
                    };
                }
                __tree_const_iterator_CppInclude_d6fb::op_inc(&raw mut begin_1);
            }
            op_shl_char_traits_i8_i8_ptr((cc_contents as *mut u8).add(16) as *mut ostream, c"\n".as_ptr());
            let mut cc_namespaces = rt::room!(NamespaceScope);
            {
                rt::temp!(t_2, [string; 3]);
                NamespaceScope::ctor(
                    &raw mut cc_namespaces,
                    (cc_contents as *mut u8).add(16) as *mut ostream,
                    initializer_list_string {
                        __begin_: {
                            {
                                let a_3 = t_2.p() as *mut string;
                                string::ctor_0(a_3, c"v8".as_ptr(), rt::zeroed!(allocator_i8));
                                string::ctor_0(a_3.add(1), c"internal".as_ptr(), rt::zeroed!(allocator_i8));
                                string::ctor_0(a_3.add(2), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                            }
                            t_2.live()
                        } as *const string,
                        __size_: 3,
                    },
                );
            }
            let _cc_namespaces = rt::guard(&raw mut cc_namespaces);
            op_shl_char_traits_i8_i8_ptr(
                (cc_contents as *mut u8).add(16) as *mut ostream,
                c"class EnumVerifier {\n".as_ptr(),
            );
            let range_2: *mut vector_EnumDescription = Ast::EnumDescriptions(GlobalContext::ast());
            for desc in rt::each(vector_EnumDescription::begin(range_2).__i_, vector_EnumDescription::end(range_2).__i_)
            {
                rt::large!(alias_checks, stringstream);
                stringstream::ctor(alias_checks);
                let _alias_checks = rt::guard(alias_checks);
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::torque::source_positions::op_shl(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    (cc_contents as *mut u8).add(16) as *mut ostream,
                                    c"  // ".as_ptr(),
                                ),
                                &raw const (*desc).name,
                            ),
                            c" (".as_ptr(),
                        ),
                        (*desc).pos,
                    ),
                    c")\n".as_ptr(),
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    (cc_contents as *mut u8).add(16) as *mut ostream,
                                    c"  void VerifyEnum_".as_ptr(),
                                ),
                                &raw const (*desc).name,
                            ),
                            c"(".as_ptr(),
                        ),
                        &raw const (*desc).constexpr_generates,
                    ),
                    c" x) {\n    switch(x) {\n".as_ptr(),
                );
                for entry in rt::each(
                    vector_Entry::begin(&raw const (*desc).entries).__i_,
                    vector_Entry::end_const(&raw const (*desc).entries).__i_,
                ) {
                    if string::empty(&raw const (*entry).alias_entry) {
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    (cc_contents as *mut u8).add(16) as *mut ostream,
                                    c"      case ".as_ptr(),
                                ),
                                &raw const (*entry).name,
                            ),
                            c": break;\n".as_ptr(),
                        );
                    } else {
                        // We don't add a case for this, because it aliases another entry, so
                        // we would have two cases for the same value.
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            (alias_checks as *mut u8).add(16) as *mut ostream,
                                            c"    static_assert(".as_ptr(),
                                        ),
                                        &raw const (*entry).name,
                                    ),
                                    c" == ".as_ptr(),
                                ),
                                &raw const (*entry).alias_entry,
                            ),
                            c");\n".as_ptr(),
                        );
                    }
                }
                if (*desc).is_open {
                    op_shl_char_traits_i8_i8_ptr(
                        (cc_contents as *mut u8).add(16) as *mut ostream,
                        c"      default: break;\n".as_ptr(),
                    );
                }
                op_shl_char_traits_i8_i8_ptr((cc_contents as *mut u8).add(16) as *mut ostream, c"    }\n".as_ptr());
                {
                    rt::temp!(t_4, string);
                    op_shl_i8_char_traits_i8_allocator_i8((cc_contents as *mut u8).add(16) as *mut ostream, {
                        stringstream::str__const(t_4.p(), alias_checks);
                        t_4.live()
                    })
                };
                op_shl_char_traits_i8_i8_ptr((cc_contents as *mut u8).add(16) as *mut ostream, c"  }\n\n".as_ptr());
            }
            op_shl_char_traits_i8_i8_ptr((cc_contents as *mut u8).add(16) as *mut ostream, c"};\n".as_ptr());
        }
        {
            rt::temp!(t_7, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_8, string);
            Self::WriteFile(
                this,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_5.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_6.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                        t_7.p(),
                                        output_directory,
                                        c"/".as_ptr(),
                                    );
                                    t_7.live()
                                },
                                &raw const file_name,
                            );
                            t_6.live()
                        },
                        c".cc".as_ptr(),
                    );
                    t_5.live()
                },
                {
                    stringstream::str__const(t_8.p(), cc_contents);
                    t_8.live()
                },
            );
        }
    }

    pub unsafe fn GenerateExportedMacrosAssembler(this: *mut Self, output_directory: *const string) {
        let mut file_name = rt::room!(string);
        string::ctor_0(&raw mut file_name, c"exported-macros-assembler".as_ptr(), rt::zeroed!(allocator_i8));
        let _file_name = rt::guard(&raw mut file_name);
        rt::large!(h_contents, stringstream);
        stringstream::ctor(h_contents);
        let _h_contents = rt::guard(h_contents);
        rt::large!(cc_contents, stringstream);
        stringstream::ctor(cc_contents);
        let _cc_contents = rt::guard(cc_contents);
        let mut h_rules = vector_KytheInlineMetadata::new();
        let _h_rules = rt::guard(&raw mut h_rules);
        let mut cc_rules = vector_KytheInlineMetadata::new();
        let _cc_rules = rt::guard(&raw mut cc_rules);
        {
            let mut include_guard = rt::room!(IncludeGuardScope);
            {
                rt::temp!(t_1, string);
                IncludeGuardScope::ctor(&raw mut include_guard, (h_contents as *mut u8).add(16) as *mut ostream, {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                        t_1.p(),
                        &raw const file_name,
                        c".h".as_ptr(),
                    );
                    t_1.live()
                });
            }
            let _include_guard = rt::guard(&raw mut include_guard);
            op_shl_char_traits_i8_i8_ptr(
                (h_contents as *mut u8).add(16) as *mut ostream,
                c"#include \"src/compiler/code-assembler.h\"\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                (h_contents as *mut u8).add(16) as *mut ostream,
                c"#include \"src/execution/frames.h\"\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                (h_contents as *mut u8).add(16) as *mut ostream,
                c"#include \"torque-generated/csa-types.h\"\n".as_ptr(),
            );
            let range_1: *const set_CppInclude = GlobalContext::CppIncludes();
            let mut begin_1 = set_CppInclude::begin(range_1);
            let end_1 = set_CppInclude::end(range_1);
            while op_ne___tree_const_iterator_CppInclude_d6fb_ref(begin_1, end_1) {
                let include: *const CppInclude = __tree_const_iterator_CppInclude_d6fb::op_deref(&raw const begin_1);
                if CppInclude::csa_selected(include) {
                    {
                        rt::temp!(t_2, string);
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    (cc_contents as *mut u8).add(16) as *mut ostream,
                                    c"#include ".as_ptr(),
                                ),
                                {
                                    StringLiteralQuote(t_2.p(), &raw const (*include).include_path);
                                    t_2.live()
                                },
                            ),
                            c"\n".as_ptr(),
                        )
                    };
                }
                __tree_const_iterator_CppInclude_d6fb::op_inc(&raw mut begin_1);
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        (cc_contents as *mut u8).add(16) as *mut ostream,
                        c"#include \"torque-generated/".as_ptr(),
                    ),
                    &raw const file_name,
                ),
                c".h\"\n".as_ptr(),
            );
            {
                let mut range_2 = rt::room!(vector_SourceId);
                SourceFileMap::AllSources(&raw mut range_2);
                let ___range3 = rt::guard(&raw mut range_2);
                for file in rt::values(
                    vector_SourceId::begin(&raw mut range_2).__i_,
                    vector_SourceId::end(&raw mut range_2).__i_,
                ) {
                    {
                        rt::temp!(t_5, string);
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, string);
                        op_shl_i8_char_traits_i8_allocator_i8((cc_contents as *mut u8).add(16) as *mut ostream, {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_3740(
                                        t_4.p(),
                                        c"#include \"torque-generated/".as_ptr(),
                                        {
                                            rt::ok!(SourceFileMap::PathFromV8RootWithoutExtension(t_5.p(), file));
                                            t_5.live()
                                        },
                                    );
                                    t_4.live()
                                },
                                c"-tq-csa.h\"\n".as_ptr(),
                            );
                            t_3.live()
                        })
                    };
                }
            }
            {
                let mut h_namespaces = rt::room!(NamespaceScope);
                {
                    rt::temp!(t_6, [string; 2]);
                    NamespaceScope::ctor(
                        &raw mut h_namespaces,
                        (h_contents as *mut u8).add(16) as *mut ostream,
                        initializer_list_string {
                            __begin_: {
                                {
                                    let a_7 = t_6.p() as *mut string;
                                    string::ctor_0(a_7, c"v8".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_7.add(1), c"internal".as_ptr(), rt::zeroed!(allocator_i8));
                                }
                                t_6.live()
                            } as *const string,
                            __size_: 2,
                        },
                    );
                }
                let _h_namespaces = rt::guard(&raw mut h_namespaces);
                let mut cc_namespaces = rt::room!(NamespaceScope);
                {
                    rt::temp!(t_8, [string; 2]);
                    NamespaceScope::ctor(
                        &raw mut cc_namespaces,
                        (cc_contents as *mut u8).add(16) as *mut ostream,
                        initializer_list_string {
                            __begin_: {
                                {
                                    let a_9 = t_8.p() as *mut string;
                                    string::ctor_0(a_9, c"v8".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_9.add(1), c"internal".as_ptr(), rt::zeroed!(allocator_i8));
                                }
                                t_8.live()
                            } as *const string,
                            __size_: 2,
                        },
                    );
                }
                let _cc_namespaces = rt::guard(&raw mut cc_namespaces);
                op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr((h_contents as *mut u8).add(16) as *mut ostream, c"class V8_EXPORT_PRIVATE TorqueGeneratedExportedMacrosAssembler {\n".as_ptr()), c" public:\n".as_ptr()), c"  explicit TorqueGeneratedExportedMacrosAssembler(compiler::CodeAssemblerState* state) : state_(state) {\n".as_ptr()), c"    USE(state_);\n".as_ptr()), c"  }\n".as_ptr());
                let range_3: *const vector_unique_ptr_Declarable = GlobalContext::AllDeclarables();
                for declarable in rt::each(
                    vector_unique_ptr_Declarable::begin(range_3).__i_,
                    vector_unique_ptr_Declarable::end_const(range_3).__i_,
                ) {
                    let mut macro_ = TorqueMacro::torque_DynamicCast_Declarable_ptr_33d36((*declarable).get());
                    if !(!macro_.is_null() && TorqueMacro::IsExportedToCSA(macro_)) {
                        continue;
                    }
                    let mut position_activator = rt::room!(ContextualVariable_e4cb_Scope);
                    ContextualVariable_e4cb_Scope::ctor_SourcePosition(
                        &raw mut position_activator,
                        &mut Declarable::Position(macro_ as *const Declarable),
                    );
                    let _position_activator = rt::guard(&raw mut position_activator);
                    let mut assembler = rt::room!(Class);
                    {
                        rt::temp!(t_10, string);
                        Class::ctor(&raw mut assembler, {
                            string::ctor_0(
                                t_10.p(),
                                c"TorqueGeneratedExportedMacrosAssembler".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_10.live()
                        });
                    }
                    let _assembler = rt::guard(&raw mut assembler);
                    let mut generated_parameter_names = vector_string::__Cr_new_47bef();
                    let _generated_parameter_names = rt::guard(&raw mut generated_parameter_names);
                    rt::large!(f, Function);
                    rt::ok!(Self::GenerateFunction(
                        f,
                        this,
                        &raw mut assembler,
                        Callable::ReadableName(macro_ as *const Callable),
                        Callable::signature(macro_ as *const Callable),
                        Callable::parameter_names(macro_ as *const Callable),
                        false,
                        &raw mut generated_parameter_names
                    ));
                    let _f = rt::guard(f);
                    let ident_pos = Declarable::IdentifierPosition(macro_ as *const Declarable);
                    if GlobalContext::has_kythe_inline_metadata() && ident_pos.source.IsValid() {
                        let mut vname_sig = rt::room!(string);
                        string::__Cr_ctor_string_ref_366d5(
                            &raw mut vname_sig,
                            Callable::ExternalName(macro_ as *const Callable),
                        );
                        let _vname_sig = rt::guard(&raw mut vname_sig);
                        let mut vname_path = rt::room!(string);
                        KytheSourceFilePath(&raw mut vname_path, ident_pos.source);
                        let _vname_path = rt::guard(&raw mut vname_path);
                        {
                            rt::temp!(t_12, ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503);
                            rt::large_temp!(t_11, __Cr_function_fn_be217);
                            Function::SetKytheCallback(f, {
                                __Cr_function_fn_be217::__Cr_ctor_Lambda_void_Lambda_647_2f1cb(t_11.p(), {
                                    {
                                        let v_13 = t_12.p();
                                        (*v_13).h_contents = h_contents;
                                        (*v_13).cc_contents = cc_contents;
                                        (*v_13).h_rules = &raw mut h_rules;
                                        (*v_13).cc_rules = &raw mut cc_rules;
                                        string::__Cr_ctor_string_ref_c350e(
                                            &raw mut (*v_13).vname_sig,
                                            &raw mut vname_sig,
                                        );
                                        string::__Cr_ctor_string_ref_c350e(
                                            &raw mut (*v_13).vname_path,
                                            &raw mut vname_path,
                                        );
                                    }
                                    t_12.live()
                                });
                                t_11.live()
                            });
                        }
                    }
                    Function::PrintDeclaration(
                        f,
                        (h_contents as *mut u8).add(16) as *mut ostream,
                        Function::kAutomaticIndentation,
                    );
                    {
                        rt::large_temp!(t_14, __Cr_function_fn_43edc);
                        rt::ok!(Function::PrintDefinition(
                            f,
                            (cc_contents as *mut u8).add(16) as *mut ostream,
                            {
                                __Cr_function_fn_43edc::__Cr_ctor_Lambda_void_Lambda_647_d27a8(
                                    t_14.p(),
                                    ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519 {
                                        macro_: &raw mut macro_,
                                        generated_parameter_names: &raw mut generated_parameter_names,
                                    },
                                );
                                t_14.live()
                            },
                            0
                        ));
                    }
                }
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (h_contents as *mut u8).add(16) as *mut ostream,
                            c" private:\n".as_ptr(),
                        ),
                        c"  compiler::CodeAssemblerState* state_;\n".as_ptr(),
                    ),
                    c"};\n".as_ptr(),
                );
            }
            EmitKytheInlineMetadata((h_contents as *mut u8).add(16) as *mut ostream, &raw const h_rules);
        }
        EmitKytheInlineMetadata((cc_contents as *mut u8).add(16) as *mut ostream, &raw const cc_rules);
        {
            rt::temp!(t_17, string);
            rt::temp!(t_16, string);
            rt::temp!(t_15, string);
            rt::temp!(t_18, string);
            Self::WriteFile(
                this,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_15.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_16.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                        t_17.p(),
                                        output_directory,
                                        c"/".as_ptr(),
                                    );
                                    t_17.live()
                                },
                                &raw const file_name,
                            );
                            t_16.live()
                        },
                        c".h".as_ptr(),
                    );
                    t_15.live()
                },
                {
                    stringstream::str__const(t_18.p(), h_contents);
                    t_18.live()
                },
            );
        }
        {
            rt::temp!(t_21, string);
            rt::temp!(t_20, string);
            rt::temp!(t_19, string);
            rt::temp!(t_22, string);
            Self::WriteFile(
                this,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_19.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_20.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                        t_21.p(),
                                        output_directory,
                                        c"/".as_ptr(),
                                    );
                                    t_21.live()
                                },
                                &raw const file_name,
                            );
                            t_20.live()
                        },
                        c".cc".as_ptr(),
                    );
                    t_19.live()
                },
                {
                    stringstream::str__const(t_22.p(), cc_contents);
                    t_22.live()
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503 {
    pub h_contents: *mut stringstream,
    pub cc_contents: *mut stringstream,
    pub h_rules: *mut vector_KytheInlineMetadata,
    pub cc_rules: *mut vector_KytheInlineMetadata,
    pub vname_sig: string,
    pub vname_path: string,
}

impl rt::Destroy for ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503) {
        ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503::dtor(this)
    }
}

pub static Lambda_TYPE_INFO_8383a: rt::Const<rt::TypeInfo> = rt::Const::new(rt::TypeInfo::new(c"ZN2v88internal6torque21ImplementationVisitor31GenerateExportedMacrosAssemblerERKNSt4__Cr12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEEE3$_1"));

impl ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503 {
    #[inline]
    pub unsafe fn torque_ctor_Lambda_ref_c1a75(this: *mut Self, p1: *const Self) {
        (*this).h_contents = (*p1).h_contents;
        (*this).cc_contents = (*p1).cc_contents;
        (*this).h_rules = (*p1).h_rules;
        (*this).cc_rules = (*p1).cc_rules;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).vname_sig, &raw const (*p1).vname_sig);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).vname_path, &raw const (*p1).vname_path);
    }

    #[inline]
    pub unsafe fn torque_ctor_Lambda_ref_39dc0(this: *mut Self, p1: *mut Self) {
        (*this).h_contents = (*p1).h_contents;
        (*this).cc_contents = (*p1).cc_contents;
        (*this).h_rules = (*p1).h_rules;
        (*this).cc_rules = (*p1).cc_rules;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).vname_sig, &raw mut (*p1).vname_sig);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).vname_path, &raw mut (*p1).vname_path);
    }

    #[inline]
    pub unsafe fn call(this: *const Self, stream: *mut ostream, begin: usize, end: usize) {
        if stream == ((*this).h_contents as *mut u8).add(16) as *mut ostream {
            {
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_1, GlobalContext_KytheInlineMetadata);
                vector_KytheInlineMetadata::push_back((*this).h_rules, {
                    GlobalContext_KytheInlineMetadata::Generates(
                        t_1.p(),
                        begin,
                        end,
                        {
                            string::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const (*this).vname_sig);
                            t_2.live()
                        },
                        {
                            string::__Cr_ctor_string_ref_366d5(t_3.p(), &raw const (*this).vname_path);
                            t_3.live()
                        },
                    );
                    t_1.live()
                });
            }
        } else if stream == ((*this).cc_contents as *mut u8).add(16) as *mut ostream {
            {
                rt::temp!(t_5, string);
                rt::temp!(t_6, string);
                rt::temp!(t_4, GlobalContext_KytheInlineMetadata);
                vector_KytheInlineMetadata::push_back((*this).cc_rules, {
                    GlobalContext_KytheInlineMetadata::Generates(
                        t_4.p(),
                        begin,
                        end,
                        {
                            string::__Cr_ctor_string_ref_366d5(t_5.p(), &raw const (*this).vname_sig);
                            t_5.live()
                        },
                        {
                            string::__Cr_ctor_string_ref_366d5(t_6.p(), &raw const (*this).vname_path);
                            t_6.live()
                        },
                    );
                    t_4.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).vname_path);
        string::dtor(&raw mut (*this).vname_sig);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519 {
    pub macro_: *mut *mut TorqueMacro,
    pub generated_parameter_names: *mut vector_string,
}

pub static Lambda_TYPE_INFO_95f8e: rt::Const<rt::TypeInfo> = rt::Const::new(rt::TypeInfo::new(c"ZN2v88internal6torque21ImplementationVisitor31GenerateExportedMacrosAssemblerERKNSt4__Cr12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEEE3$_0"));

impl ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519 {
    #[inline]
    pub unsafe fn call(this: *const Self, stream: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(stream, c"return ".as_ptr()),
                Callable::ExternalName(*(*this).macro_ as *const Callable),
            ),
            c"(state_".as_ptr(),
        );
        for name in rt::each(
            vector_string::__Cr_begin_723fd((*this).generated_parameter_names).__i_,
            vector_string::__Cr_end_98c2f((*this).generated_parameter_names).__i_,
        ) {
            op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(stream, c", ".as_ptr()), name);
        }
        op_shl_char_traits_i8_i8_ptr(stream, c");".as_ptr());
    }
}

pub unsafe fn CollectAllFields(path: *const string, field: *const Field, result: *mut vector_string) {
    if Type::StructSupertype((*field).name_and_type.type_).to_bool() {
        let mut next_path = rt::room!(string);
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut next_path,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3667(
                        t_1.p(),
                        path,
                        &raw const (*field).name_and_type.name,
                    );
                    t_1.live()
                },
                c".".as_ptr(),
            );
        }
        let _next_path = rt::guard(&raw mut next_path);
        let struct_type =
            StructType::torque_DynamicCast_TypeBase_ptr_9dac5((*field).name_and_type.type_ as *const TypeBase);
        let range_1: *const vector_Field = rt::ok!(AggregateType::fields(struct_type as *const AggregateType));
        for inner_field in rt::each(vector_Field::begin_const(range_1).__i_, vector_Field::end_const(range_1).__i_) {
            rt::ok!(CollectAllFields(&raw const next_path, inner_field, result));
        }
    } else {
        {
            rt::temp!(t_2, string);
            vector_string::__Cr_push_back_string_ref_dcb97(result, {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3667(
                    t_2.p(),
                    path,
                    &raw const (*field).name_and_type.name,
                );
                t_2.live()
            });
        }
    }
}

impl ImplementationVisitor {
    pub unsafe fn GenerateCSATypes(this: *mut Self, output_directory: *const string) {
        let mut file_name = rt::room!(string);
        string::ctor_0(&raw mut file_name, c"csa-types".as_ptr(), rt::zeroed!(allocator_i8));
        let _file_name = rt::guard(&raw mut file_name);
        rt::large!(h_contents, stringstream);
        stringstream::ctor(h_contents);
        let _h_contents = rt::guard(h_contents);
        {
            let mut include_guard = rt::room!(IncludeGuardScope);
            {
                rt::temp!(t_1, string);
                IncludeGuardScope::ctor(&raw mut include_guard, (h_contents as *mut u8).add(16) as *mut ostream, {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                        t_1.p(),
                        &raw const file_name,
                        c".h".as_ptr(),
                    );
                    t_1.live()
                });
            }
            let _include_guard = rt::guard(&raw mut include_guard);
            op_shl_char_traits_i8_i8_ptr(
                (h_contents as *mut u8).add(16) as *mut ostream,
                c"#include \"src/compiler/code-assembler.h\"\n\n".as_ptr(),
            );
            let mut h_namespaces = rt::room!(NamespaceScope);
            {
                rt::temp!(t_2, [string; 2]);
                NamespaceScope::ctor(
                    &raw mut h_namespaces,
                    (h_contents as *mut u8).add(16) as *mut ostream,
                    initializer_list_string {
                        __begin_: {
                            {
                                let a_3 = t_2.p() as *mut string;
                                string::ctor_0(a_3, c"v8".as_ptr(), rt::zeroed!(allocator_i8));
                                string::ctor_0(a_3.add(1), c"internal".as_ptr(), rt::zeroed!(allocator_i8));
                            }
                            t_2.live()
                        } as *const string,
                        __size_: 2,
                    },
                );
            }
            let _h_namespaces = rt::guard(&raw mut h_namespaces);
            // Generates headers for all structs in a topologically-sorted order, since
            // TypeOracle keeps them in the order of their resolution
            let range_1: *const vector_unique_ptr_AggregateType = TypeOracle::GetAggregateTypes();
            for type_ in rt::each(
                vector_unique_ptr_AggregateType::begin_const(range_1).__i_,
                vector_unique_ptr_AggregateType::end_const(range_1).__i_,
            ) {
                let struct_type = StructType::torque_DynamicCast_TypeBase_ptr_65c3d((*type_).get() as *mut TypeBase)
                    as *const StructType;
                if struct_type.is_null() {
                    continue;
                }
                {
                    rt::temp!(t_4, string);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                (h_contents as *mut u8).add(16) as *mut ostream,
                                c"struct ".as_ptr(),
                            ),
                            {
                                StructType::GetGeneratedTypeNameImpl(t_4.p(), struct_type);
                                t_4.live()
                            },
                        ),
                        c" {\n".as_ptr(),
                    )
                };
                let range_2: *const vector_Field = rt::ok!(AggregateType::fields(struct_type as *const AggregateType));
                for field in rt::each(vector_Field::begin_const(range_2).__i_, vector_Field::end_const(range_2).__i_) {
                    {
                        rt::temp!(t_5, string);
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                (h_contents as *mut u8).add(16) as *mut ostream,
                                c"  ".as_ptr(),
                            ),
                            {
                                rt::ok!(Type::GetGeneratedTypeName(t_5.p(), (*field).name_and_type.type_));
                                t_5.live()
                            },
                        )
                    };
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                (h_contents as *mut u8).add(16) as *mut ostream,
                                c" ".as_ptr(),
                            ),
                            &raw const (*field).name_and_type.name,
                        ),
                        c";\n".as_ptr(),
                    );
                }
                op_shl_char_traits_i8_i8_ptr(
                    (h_contents as *mut u8).add(16) as *mut ostream,
                    c"\n  std::tuple<".as_ptr(),
                );
                let mut first: bool = true;
                {
                    let mut range_3 = rt::room!(vector_const_Type_ptr);
                    rt::ok!(LowerType(&raw mut range_3, struct_type as *const Type));
                    let ___range4 = rt::guard(&raw mut range_3);
                    for lowered_type in rt::values(
                        vector_const_Type_ptr::begin(&raw mut range_3).__i_,
                        vector_const_Type_ptr::end(&raw mut range_3).__i_,
                    ) {
                        if !first {
                            op_shl_char_traits_i8_i8_ptr(
                                (h_contents as *mut u8).add(16) as *mut ostream,
                                c", ".as_ptr(),
                            );
                        }
                        first = false;
                        {
                            rt::temp!(t_6, string);
                            op_shl_i8_char_traits_i8_allocator_i8((h_contents as *mut u8).add(16) as *mut ostream, {
                                rt::ok!(Type::GetGeneratedTypeName(t_6.p(), lowered_type));
                                t_6.live()
                            })
                        };
                    }
                }
                let mut all_fields = vector_string::__Cr_new_47bef();
                let _all_fields = rt::guard(&raw mut all_fields);
                let range_4: *const vector_Field = rt::ok!(AggregateType::fields(struct_type as *const AggregateType));
                for field in rt::each(vector_Field::begin_const(range_4).__i_, vector_Field::end_const(range_4).__i_) {
                    {
                        rt::temp!(t_7, string);
                        rt::ok!(CollectAllFields(
                            {
                                string::ctor_0(t_7.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                                t_7.live()
                            },
                            field,
                            &raw mut all_fields
                        ));
                    }
                }
                op_shl_char_traits_i8_i8_ptr(
                    (h_contents as *mut u8).add(16) as *mut ostream,
                    c"> Flatten() const {\n    return std::make_tuple(".as_ptr(),
                );
                PrintCommaSeparatedList_vector_string(
                    (h_contents as *mut u8).add(16) as *mut ostream,
                    &raw const all_fields,
                );
                op_shl_char_traits_i8_i8_ptr((h_contents as *mut u8).add(16) as *mut ostream, c");\n".as_ptr());
                op_shl_char_traits_i8_i8_ptr((h_contents as *mut u8).add(16) as *mut ostream, c"  }\n".as_ptr());
                op_shl_char_traits_i8_i8_ptr((h_contents as *mut u8).add(16) as *mut ostream, c"};\n".as_ptr());
            }
        }
        {
            rt::temp!(t_10, string);
            rt::temp!(t_9, string);
            rt::temp!(t_8, string);
            rt::temp!(t_11, string);
            Self::WriteFile(
                this,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_8.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_9.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                        t_10.p(),
                                        output_directory,
                                        c"/".as_ptr(),
                                    );
                                    t_10.live()
                                },
                                &raw const file_name,
                            );
                            t_9.live()
                        },
                        c".h".as_ptr(),
                    );
                    t_8.live()
                },
                {
                    stringstream::str__const(t_11.p(), h_contents);
                    t_11.live()
                },
            );
        }
    }
}

pub unsafe fn ReportAllUnusedMacros() {
    let range_1: *const vector_unique_ptr_Declarable = GlobalContext::AllDeclarables();
    for declarable in rt::each(
        vector_unique_ptr_Declarable::begin(range_1).__i_,
        vector_unique_ptr_Declarable::end_const(range_1).__i_,
    ) {
        if !Declarable::IsMacro((*declarable).op_arrow()) || Declarable::IsExternMacro((*declarable).op_arrow()) {
            continue;
        }
        let macro_ = Macro::cast((*declarable).get());
        if Macro::IsUsed(macro_) {
            continue;
        }
        if Declarable::IsTorqueMacro(macro_ as *const Declarable)
            && TorqueMacro::IsExportedToCSA(TorqueMacro::cast(macro_ as *mut Declarable))
        {
            continue;
        }
        // TODO(gsps): Mark methods of generic structs used if they are used in any
        // instantiation
        let method = Method::DynamicCast(macro_ as *mut Declarable);
        if !method.is_null() {
            let struct_type =
                StructType::torque_DynamicCast_TypeBase_ptr_65c3d(Method::aggregate_type(method) as *mut TypeBase);
            if !struct_type.is_null() {
                if __optional_storage_base_SpecializationKey_GenericType::has_value(
                    &raw const (*Type::GetSpecializedFrom(struct_type as *const Type)).base.base.base.base.base,
                ) {
                    continue;
                }
            }
        }
        let mut ignored_prefixes = rt::room!(vector_string);
        {
            rt::temp!(t_1, [string; 3]);
            vector_string::__Cr_ctor_initializer_list_string_bb016(
                &raw mut ignored_prefixes,
                initializer_list_string {
                    __begin_: {
                        {
                            let a_2 = t_1.p() as *mut string;
                            string::ctor_0(a_2, c"Convert<".as_ptr(), rt::zeroed!(allocator_i8));
                            string::ctor_0(a_2.add(1), c"Cast<".as_ptr(), rt::zeroed!(allocator_i8));
                            string::ctor_0(a_2.add(2), c"FromConstexpr<".as_ptr(), rt::zeroed!(allocator_i8));
                        }
                        t_1.live()
                    } as *const string,
                    __size_: 3,
                },
            );
        }
        let _ignored_prefixes = rt::guard(&raw mut ignored_prefixes);
        let mut name = rt::room!(string);
        string::__Cr_ctor_string_ref_366d5(&raw mut name, Callable::ReadableName(macro_ as *const Callable));
        let _name = rt::guard(&raw mut name);
        let ignore: bool = StartsWithSingleUnderscore(&raw const name)
            || any_of___wrap_iter_string_ptr_Lambda(
                vector_string::__Cr_begin_723fd(&raw mut ignored_prefixes),
                vector_string::__Cr_end_98c2f(&raw mut ignored_prefixes),
                ReportAllUnusedMacros_Lambda { name: &raw const name },
            );
        if !ignore {
            {
                rt::temp!(t_3, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Lint_i8_array_ref_87a3(
                            t_3.p(),
                            c"Macro '".as_ptr() as *const [i8; 8],
                            Callable::ReadableName(macro_ as *const Callable),
                            c"' is never used.".as_ptr() as *const [i8; 17],
                        );
                        t_3.live()
                    },
                    Declarable::IdentifierPosition(macro_ as *const Declarable),
                )
            };
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReportAllUnusedMacros_Lambda {
    pub name: *const string,
}

impl ReportAllUnusedMacros_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, prefix: *const string) -> bool { StringStartsWith((*this).name, prefix) }
}

// LocationReference is the representation of an l-value, so a value that might
// allow for assignment. For uniformity, this class can also represent
// unassignable temporaries. Assignable values fall in two categories:
//   - stack ranges that represent mutable variables, including structs.
//   - field or element access expressions that generate operator calls.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationReference {
    pub variable_: optional_VisitResult,
    pub temporary_: optional_VisitResult,
    pub temporary_description_: optional_string,
    pub heap_reference_: optional_VisitResult,
    pub heap_reference_synchronization_: FieldSynchronization,
    pub heap_slice_: optional_VisitResult,
    pub eval_function_: optional_string,
    pub assign_function_: optional_string,
    pub call_arguments_: VisitResultVector,
    pub binding_: optional_Binding_LocalValue_ptr,
    // The location of the bitfield struct that contains this bitfield, if this
    // reference is a bitfield access. Uses a shared_ptr so that LocationReference
    // is copyable, allowing us to set this field equal to a copy of a
    // stack-allocated LocationReference.
    pub bit_field_struct_: shared_ptr_const_LocationReference,
    pub bit_field_: optional_BitField,
}

impl rt::Destroy for LocationReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocationReference) { LocationReference::dtor(this) }
}

impl LocationReference {
    #[inline]
    pub unsafe fn torque_ctor_LocationReference_ref_27d21(this: *mut Self, p1: *const Self) {
        optional_VisitResult::__Cr_ctor_optional_VisitResult_ref_19f69(
            &raw mut (*this).variable_,
            &raw const (*p1).variable_,
        );
        optional_VisitResult::__Cr_ctor_optional_VisitResult_ref_19f69(
            &raw mut (*this).temporary_,
            &raw const (*p1).temporary_,
        );
        optional_string::__Cr_ctor_optional_string_ref_c1eb7(
            &raw mut (*this).temporary_description_,
            &raw const (*p1).temporary_description_,
        );
        optional_VisitResult::__Cr_ctor_optional_VisitResult_ref_19f69(
            &raw mut (*this).heap_reference_,
            &raw const (*p1).heap_reference_,
        );
        (*this).heap_reference_synchronization_ = (*p1).heap_reference_synchronization_;
        optional_VisitResult::__Cr_ctor_optional_VisitResult_ref_19f69(
            &raw mut (*this).heap_slice_,
            &raw const (*p1).heap_slice_,
        );
        optional_string::__Cr_ctor_optional_string_ref_c1eb7(
            &raw mut (*this).eval_function_,
            &raw const (*p1).eval_function_,
        );
        optional_string::__Cr_ctor_optional_string_ref_c1eb7(
            &raw mut (*this).assign_function_,
            &raw const (*p1).assign_function_,
        );
        VisitResultVector::ctor(&raw mut (*this).call_arguments_, &raw const (*p1).call_arguments_);
        (*this).binding_ = (*p1).binding_;
        (*this).bit_field_struct_ =
            shared_ptr_const_LocationReference::__Cr_new_shared_ptr_const_LocationReference_ref_caf41(
                (*p1).bit_field_struct_,
            );
        optional_BitField::__Cr_ctor_optional_BitField_ref_62e42(
            &raw mut (*this).bit_field_,
            &raw const (*p1).bit_field_,
        );
    }

    #[inline]
    pub unsafe fn torque_ctor_LocationReference_ref_5a2c3(this: *mut Self, p1: *mut Self) {
        optional_VisitResult::__Cr_ctor_optional_VisitResult_ref_b33f1(
            &raw mut (*this).variable_,
            &raw mut (*p1).variable_,
        );
        optional_VisitResult::__Cr_ctor_optional_VisitResult_ref_b33f1(
            &raw mut (*this).temporary_,
            &raw mut (*p1).temporary_,
        );
        optional_string::__Cr_ctor_optional_string_ref_aba3b(
            &raw mut (*this).temporary_description_,
            &raw mut (*p1).temporary_description_,
        );
        optional_VisitResult::__Cr_ctor_optional_VisitResult_ref_b33f1(
            &raw mut (*this).heap_reference_,
            &raw mut (*p1).heap_reference_,
        );
        (*this).heap_reference_synchronization_ = (*p1).heap_reference_synchronization_;
        optional_VisitResult::__Cr_ctor_optional_VisitResult_ref_b33f1(
            &raw mut (*this).heap_slice_,
            &raw mut (*p1).heap_slice_,
        );
        optional_string::__Cr_ctor_optional_string_ref_aba3b(
            &raw mut (*this).eval_function_,
            &raw mut (*p1).eval_function_,
        );
        optional_string::__Cr_ctor_optional_string_ref_aba3b(
            &raw mut (*this).assign_function_,
            &raw mut (*p1).assign_function_,
        );
        (*this).call_arguments_ = VisitResultVector::new_VisitResultVector_ref(&raw mut (*p1).call_arguments_);
        (*this).binding_ = (*p1).binding_;
        (*this).bit_field_struct_ =
            shared_ptr_const_LocationReference::__Cr_new_shared_ptr_const_LocationReference_ref_dcd30(
                &raw mut (*p1).bit_field_struct_,
            );
        optional_BitField::__Cr_ctor_optional_BitField_ref_b3d0f(
            &raw mut (*this).bit_field_,
            &raw mut (*p1).bit_field_,
        );
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        optional_VisitResult::op_assign_optional_VisitResult_ref(&raw mut (*this).variable_, &raw mut (*p1).variable_);
        optional_VisitResult::op_assign_optional_VisitResult_ref(
            &raw mut (*this).temporary_,
            &raw mut (*p1).temporary_,
        );
        optional_string::__Cr_op_assign_optional_string_ref_dc68f(
            &raw mut (*this).temporary_description_,
            &raw mut (*p1).temporary_description_,
        );
        optional_VisitResult::op_assign_optional_VisitResult_ref(
            &raw mut (*this).heap_reference_,
            &raw mut (*p1).heap_reference_,
        );
        (*this).heap_reference_synchronization_ = (*p1).heap_reference_synchronization_;
        optional_VisitResult::op_assign_optional_VisitResult_ref(
            &raw mut (*this).heap_slice_,
            &raw mut (*p1).heap_slice_,
        );
        optional_string::__Cr_op_assign_optional_string_ref_dc68f(
            &raw mut (*this).eval_function_,
            &raw mut (*p1).eval_function_,
        );
        optional_string::__Cr_op_assign_optional_string_ref_dc68f(
            &raw mut (*this).assign_function_,
            &raw mut (*p1).assign_function_,
        );
        VisitResultVector::op_assign(&raw mut (*this).call_arguments_, &raw mut (*p1).call_arguments_);
        (*this).binding_ = (*p1).binding_;
        shared_ptr_const_LocationReference::op_assign(
            &raw mut (*this).bit_field_struct_,
            &raw mut (*p1).bit_field_struct_,
        );
        optional_BitField::op_assign(&raw mut (*this).bit_field_, &raw mut (*p1).bit_field_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_BitField::dtor(&raw mut (*this).bit_field_);
        shared_ptr_const_LocationReference::dtor(&raw mut (*this).bit_field_struct_);
        VisitResultVector::dtor(&raw mut (*this).call_arguments_);
        optional_string::dtor(&raw mut (*this).assign_function_);
        optional_string::dtor(&raw mut (*this).eval_function_);
        optional_VisitResult::dtor(&raw mut (*this).heap_slice_);
        optional_VisitResult::dtor(&raw mut (*this).heap_reference_);
        optional_string::dtor(&raw mut (*this).temporary_description_);
        optional_VisitResult::dtor(&raw mut (*this).temporary_);
        optional_VisitResult::dtor(&raw mut (*this).variable_);
    }

    // An assignable stack range.
    #[inline]
    pub unsafe fn VariableAccess(ret: *mut Self, variable: *mut VisitResult, binding: optional_Binding_LocalValue_ptr) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        optional_VisitResult::op_assign_VisitResult_0(&raw mut (*ret).variable_, variable);
        (*ret).binding_ = binding;
        _result.forget();
    }

    // An unassignable value. {description} is only used for error messages.
    #[inline]
    pub unsafe fn Temporary(ret: *mut Self, temporary: *mut VisitResult, description: *mut string) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        optional_VisitResult::op_assign_VisitResult_0(&raw mut (*ret).temporary_, temporary);
        optional_string::__Cr_op_assign_string_0_string_ref_444_2a0fe(
            &raw mut (*ret).temporary_description_,
            description,
        );
        _result.forget();
    }

    // A heap reference, that is, a tagged value and an offset to encode an inner
    // pointer.
    #[inline]
    pub unsafe fn HeapReference(
        ret: *mut Self,
        heap_reference: *mut VisitResult,
        synchronization: FieldSynchronization,
    ) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        optional_VisitResult::op_assign_VisitResult_0(&raw mut (*ret).heap_reference_, heap_reference);
        (*ret).heap_reference_synchronization_ = synchronization;
        _result.forget();
    }

    // A reference to an array on the heap. That is, a tagged value, an offset to
    // encode an inner pointer, and the number of elements.
    #[inline]
    pub unsafe fn HeapSlice(ret: *mut Self, heap_slice: *mut VisitResult) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        optional_VisitResult::op_assign_VisitResult_0(&raw mut (*ret).heap_slice_, heap_slice);
        _result.forget();
    }

    #[inline]
    pub unsafe fn ArrayAccess(ret: *mut Self, base: *mut VisitResult, offset: *mut VisitResult) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        {
            rt::temp!(t_1, string);
            optional_string::__Cr_op_assign_string_0_string_ref_444_2a0fe(&raw mut (*ret).eval_function_, {
                string::ctor_0(t_1.p(), c"[]".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            })
        };
        {
            rt::temp!(t_2, string);
            optional_string::__Cr_op_assign_string_0_string_ref_444_2a0fe(&raw mut (*ret).assign_function_, {
                string::ctor_0(t_2.p(), c"[]=".as_ptr(), rt::zeroed!(allocator_i8));
                t_2.live()
            })
        };
        {
            rt::temp!(t_4, [VisitResult; 2]);
            rt::temp!(t_3, VisitResultVector);
            VisitResultVector::op_assign(&raw mut (*ret).call_arguments_, {
                VisitResultVector::ctor_initializer_list_VisitResult(
                    t_3.p(),
                    initializer_list_VisitResult {
                        __begin_: {
                            {
                                let a_5 = t_4.p() as *mut VisitResult;
                                VisitResult::torque_ctor_VisitResult_ref_dcf38(a_5, base);
                                VisitResult::torque_ctor_VisitResult_ref_dcf38(a_5.add(1), offset);
                            }
                            t_4.live()
                        } as *const VisitResult,
                        __size_: 2,
                    },
                );
                t_3.live()
            })
        };
        _result.forget();
    }

    #[inline]
    pub unsafe fn FieldAccess(ret: *mut Self, object: *mut VisitResult, fieldname: *mut string) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        {
            rt::temp!(t_1, string);
            optional_string::__Cr_op_assign_string_0_string_ref_444_2a0fe(&raw mut (*ret).eval_function_, {
                op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c".".as_ptr(), fieldname);
                t_1.live()
            })
        };
        {
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            optional_string::__Cr_op_assign_string_0_string_ref_444_2a0fe(&raw mut (*ret).assign_function_, {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_2.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_3.p(), c".".as_ptr(), fieldname);
                        t_3.live()
                    },
                    c"=".as_ptr(),
                );
                t_2.live()
            })
        };
        {
            rt::temp!(t_5, [VisitResult; 1]);
            rt::temp!(t_4, VisitResultVector);
            VisitResultVector::op_assign(&raw mut (*ret).call_arguments_, {
                VisitResultVector::ctor_initializer_list_VisitResult(
                    t_4.p(),
                    initializer_list_VisitResult {
                        __begin_: {
                            let a_6 = t_5.p() as *mut VisitResult;
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(a_6, object);
                            t_5.live()
                        } as *const VisitResult,
                        __size_: 1,
                    },
                );
                t_4.live()
            })
        };
        _result.forget();
    }

    #[inline]
    pub unsafe fn BitFieldAccess(ret: *mut Self, object: *const Self, field: *mut BitField) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        shared_ptr_const_LocationReference::op_assign_LocationReference_0(
            &raw mut (*ret).bit_field_struct_,
            &mut rt::scoped(make_shared_acff(object)).0,
        );
        optional_BitField::op_assign_BitField_0(&raw mut (*ret).bit_field_, field);
        _result.forget();
    }

    #[inline]
    pub unsafe fn IsConst(this: *const Self) -> bool {
        if Self::IsHeapReference(this) {
            let mut is_const = false;
            let success: bool = rt::ok!(TypeOracle::MatchReferenceGeneric(
                VisitResult::type_(Self::heap_reference(this)),
                &raw mut is_const
            ))
            .base
            .base
            .base
            .base
            .base
            .has_value();
            rt::check!(success, V8_Fatal, c"success");
            return is_const;
        }
        Self::IsTemporary(this)
    }

    #[inline]
    pub unsafe fn IsVariableAccess(this: *const Self) -> bool {
        __optional_storage_base_VisitResult::has_value(&raw const (*this).variable_.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn variable(this: *const Self) -> *const VisitResult {
        optional_VisitResult::op_deref_const(&raw const (*this).variable_)
    }

    #[inline]
    pub unsafe fn IsTemporary(this: *const Self) -> bool {
        __optional_storage_base_VisitResult::has_value(&raw const (*this).temporary_.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn temporary(this: *const Self) -> *const VisitResult {
        optional_VisitResult::op_deref_const(&raw const (*this).temporary_)
    }

    #[inline]
    pub unsafe fn IsHeapReference(this: *const Self) -> bool {
        __optional_storage_base_VisitResult::has_value(&raw const (*this).heap_reference_.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn heap_reference(this: *const Self) -> *const VisitResult {
        optional_VisitResult::op_deref_const(&raw const (*this).heap_reference_)
    }

    #[inline]
    pub unsafe fn heap_reference_synchronization(this: *const Self) -> FieldSynchronization {
        (*this).heap_reference_synchronization_
    }

    #[inline]
    pub unsafe fn IsHeapSlice(this: *const Self) -> bool {
        __optional_storage_base_VisitResult::has_value(&raw const (*this).heap_slice_.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn heap_slice(this: *const Self) -> *const VisitResult {
        optional_VisitResult::op_deref_const(&raw const (*this).heap_slice_)
    }

    #[inline]
    pub unsafe fn IsBitFieldAccess(this: *const Self) -> bool {
        let is_bitfield_access: bool =
            !op_eq_const_LocationReference((*this).bit_field_struct_, std::ptr::null_mut::<rt::c_void>());
        is_bitfield_access
    }

    #[inline]
    pub unsafe fn bit_field_struct_location(this: *const Self) -> *const Self { (*this).bit_field_struct_.op_deref() }

    #[inline]
    pub unsafe fn bit_field(this: *const Self) -> *const BitField {
        optional_BitField::op_deref(&raw const (*this).bit_field_)
    }

    #[inline]
    pub unsafe fn ReferencedType(this: *const Self) -> optional_const_Type_ptr {
        if Self::IsHeapReference(this) {
            return optional_const_Type_ptr::new_const_Type_ptr_0(*optional_const_Type_ptr::__Cr_op_deref_29aad(
                &mut rt::ok!(TypeOracle::MatchReferenceGeneric(
                    VisitResult::type_(Self::heap_reference(this)),
                    std::ptr::null_mut::<bool>()
                )),
            ));
        }
        if Self::IsHeapSlice(this) {
            let mut type_ = Type::MatchUnaryGeneric(
                VisitResult::type_(Self::heap_slice(this)),
                rt::ok!(TypeOracle::GetMutableSliceGeneric()),
            );
            if type_.to_bool() {
                return optional_const_Type_ptr::__Cr_new_Type_ptr_ref_0_Type_ptr_ref_389_13103(
                    *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut type_),
                );
            }
            return Type::MatchUnaryGeneric(
                VisitResult::type_(Self::heap_slice(this)),
                rt::ok!(TypeOracle::GetConstSliceGeneric()),
            );
        }
        if Self::IsBitFieldAccess(this) {
            return optional_const_Type_ptr::__Cr_new_Type_ptr_ref_0_Type_ptr_ref_389_62f6c(
                (*optional_BitField::op_arrow(&raw const (*this).bit_field_)).name_and_type.type_,
            );
        }
        if Self::IsVariableAccess(this) || Self::IsHeapSlice(this) || Self::IsTemporary(this) {
            return optional_const_Type_ptr::new_const_Type_ptr_0(VisitResult::type_(Self::GetVisitResult(this)));
        }
        optional_const_Type_ptr::new_nullopt_t(nullopt)
    }

    #[inline]
    pub unsafe fn GetVisitResult(this: *const Self) -> *const VisitResult {
        if Self::IsVariableAccess(this) {
            return Self::variable(this);
        }
        if Self::IsHeapSlice(this) {
            return Self::heap_slice(this);
        }
        Self::temporary(this)
    }

    // For error reporting.
    #[inline]
    pub unsafe fn temporary_description(this: *const Self) -> *const string {
        optional_string::__Cr_op_deref_const_e516a(&raw const (*this).temporary_description_)
    }

    #[inline]
    pub unsafe fn IsCallAccess(this: *const Self) -> bool {
        let is_call_access = __optional_storage_base_string::__Cr_has_value_const_f8dab(
            &raw const (*this).eval_function_.base.base.base.base.base,
        );
        is_call_access
    }

    #[inline]
    pub unsafe fn call_arguments(this: *const Self) -> *const VisitResultVector { &raw const (*this).call_arguments_ }

    #[inline]
    pub unsafe fn eval_function(this: *const Self) -> *const string {
        optional_string::__Cr_op_deref_const_e516a(&raw const (*this).eval_function_)
    }

    #[inline]
    pub unsafe fn assign_function(this: *const Self) -> *const string {
        optional_string::__Cr_op_deref_const_e516a(&raw const (*this).assign_function_)
    }

    #[inline]
    pub unsafe fn binding(this: *const Self) -> optional_Binding_LocalValue_ptr { (*this).binding_ }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).variable_ = optional_VisitResult::new();
        (*this).temporary_ = optional_VisitResult::new();
        (*this).temporary_description_ = optional_string::__Cr_new_590fe();
        (*this).heap_reference_ = optional_VisitResult::new();
        (*this).heap_reference_synchronization_ = field_synchronization::kNone;
        (*this).heap_slice_ = optional_VisitResult::new();
        (*this).eval_function_ = optional_string::__Cr_new_590fe();
        (*this).assign_function_ = optional_string::__Cr_new_590fe();
        (*this).call_arguments_ = VisitResultVector::new();
        (*this).binding_ = optional_Binding_LocalValue_ptr::new();
        (*this).bit_field_struct_ = shared_ptr_const_LocationReference::new();
        (*this).bit_field_ = optional_BitField::new();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializerResults {
    pub names: vector_Identifier_ptr,
    pub field_value_map: map_string_VisitResult,
}

impl rt::Destroy for InitializerResults {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitializerResults) { InitializerResults::dtor(this) }
}

impl InitializerResults {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).names = vector_Identifier_ptr::new();
        map_string_VisitResult::ctor(&raw mut (*this).field_value_map);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        map_string_VisitResult::dtor(&raw mut (*this).field_value_map);
        vector_Identifier_ptr::dtor(&raw mut (*this).names);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayoutForInitialization {
    pub array_lengths: map_string_VisitResult,
    pub offsets: map_string_VisitResult,
    pub size: VisitResult,
}

impl rt::Destroy for LayoutForInitialization {
    #[inline(always)]
    unsafe fn destroy(this: *mut LayoutForInitialization) { LayoutForInitialization::dtor(this) }
}

impl LayoutForInitialization {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        map_string_VisitResult::ctor(&raw mut (*this).array_lengths);
        map_string_VisitResult::ctor(&raw mut (*this).offsets);
        (*this).size = VisitResult::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        VisitResult::dtor(&raw mut (*this).size);
        map_string_VisitResult::dtor(&raw mut (*this).offsets);
        map_string_VisitResult::dtor(&raw mut (*this).array_lengths);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BindingsManager_LocalLabel {
    pub current_bindings_: unordered_map_string_e2d2,
}

impl rt::Destroy for BindingsManager_LocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut BindingsManager_LocalLabel) { BindingsManager_LocalLabel::dtor(this) }
}

impl BindingsManager_LocalLabel {
    #[inline]
    pub unsafe fn new() -> Self { Self { current_bindings_: unordered_map_string_e2d2::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unordered_map_string_e2d2::dtor(&raw mut (*this).current_bindings_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BindingsManager_LocalValue {
    pub current_bindings_: unordered_map_string_06d4,
}

impl rt::Destroy for BindingsManager_LocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut BindingsManager_LocalValue) { BindingsManager_LocalValue::dtor(this) }
}

impl BindingsManager_LocalValue {
    #[inline]
    pub unsafe fn new() -> Self { Self { current_bindings_: unordered_map_string_06d4::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unordered_map_string_06d4::dtor(&raw mut (*this).current_bindings_); }
}

impl BindingsManager_LocalLabel {
    #[inline]
    pub unsafe fn TryLookup(this: *mut Self, name: *const string) -> optional_Binding_LocalLabel_ptr {
        if StartsWithSingleUnderscore(name) {
            {
                rt::temp!(t_1, MessageBuilder);
                {
                    MessageBuilder::Throw({
                        Error_i8_array_ref_5592(
                            t_1.p(),
                            c"Trying to reference '".as_ptr() as *const [i8; 22],
                            name,
                            c"' which is marked as unused.".as_ptr() as *const [i8; 29],
                        );
                        t_1.live()
                    });
                    return rt::nothing();
                }
            }
        }
        let mut binding = *unordered_map_string_e2d2::op_index(&raw mut (*this).current_bindings_, name);
        if binding.to_bool() {
            Binding_LocalLabel::SetUsed(*optional_Binding_LocalLabel_ptr::op_deref(&raw mut binding));
        }
        binding
    }
}

impl BindingsManager_LocalValue {
    #[inline]
    pub unsafe fn TryLookup(this: *mut Self, name: *const string) -> optional_Binding_LocalValue_ptr {
        if StartsWithSingleUnderscore(name) {
            {
                rt::temp!(t_1, MessageBuilder);
                {
                    MessageBuilder::Throw({
                        Error_i8_array_ref_5592(
                            t_1.p(),
                            c"Trying to reference '".as_ptr() as *const [i8; 22],
                            name,
                            c"' which is marked as unused.".as_ptr() as *const [i8; 29],
                        );
                        t_1.live()
                    });
                    return rt::nothing();
                }
            }
        }
        let mut binding = *unordered_map_string_06d4::op_index(&raw mut (*this).current_bindings_, name);
        if binding.to_bool() {
            Binding_LocalValue::SetUsed(*optional_Binding_LocalValue_ptr::__Cr_op_deref_42cbc(&raw mut binding));
        }
        binding
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Binding_LocalLabel {
    pub base: LocalLabel,
    pub manager_: *mut BindingsManager_LocalLabel,
    pub name_: string,
    pub previous_binding_: optional_Binding_LocalLabel_ptr,
    pub declaration_position_: SourcePosition,
    pub used_: bool,
    pub written_: bool,
    pub unique_index_: usize,
}

impl rt::Destroy for Binding_LocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut Binding_LocalLabel) {
        let _hidden = rt::hide_thrown();
        Binding_LocalLabel::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Binding_LocalValue {
    pub base: LocalValue,
    pub manager_: *mut BindingsManager_LocalValue,
    pub name_: string,
    pub previous_binding_: optional_Binding_LocalValue_ptr,
    pub declaration_position_: SourcePosition,
    pub used_: bool,
    pub written_: bool,
    pub unique_index_: usize,
}

impl rt::Destroy for Binding_LocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut Binding_LocalValue) {
        let _hidden = rt::hide_thrown();
        Binding_LocalValue::dtor(this)
    }
}

impl Binding_LocalLabel {
    #[inline]
    pub unsafe fn ctor_LocalLabel(
        this: *mut Self,
        manager: *mut BindingsManager_LocalLabel,
        name: *const string,
        args: *mut LocalLabel,
    ) {
        *(this as *mut LocalLabel) = LocalLabel::new(args);
        (*this).manager_ = manager;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).name_, name);
        (*this).previous_binding_ = optional_Binding_LocalLabel_ptr::new_Binding_LocalLabel_ptr_0(this);
        (*this).declaration_position_ = *ContextualVariable_e4cb::Get();
        (*this).used_ = false;
        (*this).written_ = false;
        let v_2 = *next_unique_binding_index.p();
        *next_unique_binding_index.p() = v_2.wrapping_add(1);
        (*this).unique_index_ = v_2;
        swap_Binding_LocalLabel_ptr_0(
            &raw mut (*this).previous_binding_,
            unordered_map_string_e2d2::op_index(&raw mut (*(*this).manager_).current_bindings_, name),
        );
    }
}

impl Binding_LocalValue {
    #[inline]
    pub unsafe fn ctor_LocalValue(
        this: *mut Self,
        manager: *mut BindingsManager_LocalValue,
        name: *const string,
        args: *mut LocalValue,
    ) {
        LocalValue::torque_ctor_LocalValue_ref_7c69e(this as *mut LocalValue, args);
        (*this).manager_ = manager;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).name_, name);
        (*this).previous_binding_ = optional_Binding_LocalValue_ptr::new_Binding_LocalValue_ptr_0(this);
        (*this).declaration_position_ = *ContextualVariable_e4cb::Get();
        (*this).used_ = false;
        (*this).written_ = false;
        let v_2 = *next_unique_binding_index.p();
        *next_unique_binding_index.p() = v_2.wrapping_add(1);
        (*this).unique_index_ = v_2;
        swap_Binding_LocalValue_ptr_0(
            &raw mut (*this).previous_binding_,
            unordered_map_string_06d4::op_index(&raw mut (*(*this).manager_).current_bindings_, name),
        );
    }
}

impl Binding_LocalLabel {
    #[inline]
    pub unsafe fn ctor_LocalLabel_Identifier_ptr(
        this: *mut Self,
        manager: *mut BindingsManager_LocalLabel,
        name: *const Identifier,
        args: *mut LocalLabel,
    ) {
        Self::ctor_LocalLabel(this, manager, &raw const (*name).value, args);
        (*this).declaration_position_ = (*name).base.pos;
    }
}

impl Binding_LocalValue {
    #[inline]
    pub unsafe fn ctor_LocalValue_Identifier_ptr(
        this: *mut Self,
        manager: *mut BindingsManager_LocalValue,
        name: *const Identifier,
        args: *mut LocalValue,
    ) {
        Self::ctor_LocalValue(this, manager, &raw const (*name).value, args);
        (*this).declaration_position_ = (*name).base.pos;
    }
}

impl Binding_LocalLabel {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).used_ && !Self::SkipLintCheck(this) {
            {
                rt::temp!(t_2, string);
                rt::temp!(t_1, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Lint_string_ebb1(
                            t_1.p(),
                            {
                                Self::BindingTypeString(t_2.p(), this);
                                t_2.live()
                            },
                            c"'".as_ptr() as *const [i8; 2],
                            &raw const (*this).name_,
                            c"' is never used. Prefix with '_' if this is intentional.".as_ptr() as *const [i8; 57],
                        );
                        t_1.live()
                    },
                    (*this).declaration_position_,
                )
            };
        }
        if Self::CheckWritten(this) && !(*this).written_ && !Self::SkipLintCheck(this) {
            {
                rt::temp!(t_4, string);
                rt::temp!(t_3, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Lint_string_3e02(
                            t_3.p(),
                            {
                                Self::BindingTypeString(t_4.p(), this);
                                t_4.live()
                            },
                            c"'".as_ptr() as *const [i8; 2],
                            &raw const (*this).name_,
                            c"' is never assigned to. Use 'const' instead of 'let'.".as_ptr() as *const [i8; 54],
                        );
                        t_3.live()
                    },
                    (*this).declaration_position_,
                )
            };
        }
        optional_Binding_LocalLabel_ptr::op_assign(
            unordered_map_string_e2d2::op_index(
                &raw mut (*(*this).manager_).current_bindings_,
                &raw const (*this).name_,
            ),
            &raw const (*this).previous_binding_,
        );
        string::dtor(&raw mut (*this).name_);
        LocalLabel::dtor(this as *mut LocalLabel);
    }
}

impl Binding_LocalValue {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).used_ && !Self::SkipLintCheck(this) {
            {
                rt::temp!(t_2, string);
                rt::temp!(t_1, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Lint_string_ebb1(
                            t_1.p(),
                            {
                                Self::BindingTypeString(t_2.p(), this);
                                t_2.live()
                            },
                            c"'".as_ptr() as *const [i8; 2],
                            &raw const (*this).name_,
                            c"' is never used. Prefix with '_' if this is intentional.".as_ptr() as *const [i8; 57],
                        );
                        t_1.live()
                    },
                    (*this).declaration_position_,
                )
            };
        }
        if rt::ok!(Self::CheckWritten(this), rt::uncaught()) && !(*this).written_ && !Self::SkipLintCheck(this) {
            {
                rt::temp!(t_4, string);
                rt::temp!(t_3, MessageBuilder);
                MessageBuilder::Position(
                    {
                        Lint_string_3e02(
                            t_3.p(),
                            {
                                Self::BindingTypeString(t_4.p(), this);
                                t_4.live()
                            },
                            c"'".as_ptr() as *const [i8; 2],
                            &raw const (*this).name_,
                            c"' is never assigned to. Use 'const' instead of 'let'.".as_ptr() as *const [i8; 54],
                        );
                        t_3.live()
                    },
                    (*this).declaration_position_,
                )
            };
        }
        optional_Binding_LocalValue_ptr::op_assign(
            unordered_map_string_06d4::op_index(
                &raw mut (*(*this).manager_).current_bindings_,
                &raw const (*this).name_,
            ),
            &raw const (*this).previous_binding_,
        );
        string::dtor(&raw mut (*this).name_);
        LocalValue::dtor(this as *mut LocalValue);
    }
}

impl Binding_LocalLabel {
    #[inline]
    pub unsafe fn name(this: *const Self) -> *const string { &raw const (*this).name_ }
}

impl Binding_LocalValue {
    #[inline]
    pub unsafe fn name(this: *const Self) -> *const string { &raw const (*this).name_ }
}

impl Binding_LocalLabel {
    #[inline]
    pub unsafe fn declaration_position(this: *const Self) -> SourcePosition { (*this).declaration_position_ }
}

impl Binding_LocalValue {
    #[inline]
    pub unsafe fn declaration_position(this: *const Self) -> SourcePosition { (*this).declaration_position_ }
}

impl Binding_LocalLabel {
    #[inline]
    pub unsafe fn SetUsed(this: *mut Self) { (*this).used_ = true; }
}

impl Binding_LocalValue {
    #[inline]
    pub unsafe fn SetUsed(this: *mut Self) { (*this).used_ = true; }

    #[inline]
    pub unsafe fn SetWritten(this: *mut Self) { (*this).written_ = true; }
}

impl Binding_LocalLabel {
    #[inline]
    pub unsafe fn unique_index(this: *const Self) -> usize { (*this).unique_index_ }
}

impl Binding_LocalValue {
    #[inline]
    pub unsafe fn unique_index(this: *const Self) -> usize { (*this).unique_index_ }
}

impl Binding_LocalLabel {
    #[inline]
    pub unsafe fn SkipLintCheck(this: *const Self) -> bool {
        string::length(&raw const (*this).name_) > 0
            && *string::op_index_const(&raw const (*this).name_, 0) as u8 == b'_'
    }
}

impl Binding_LocalValue {
    #[inline]
    pub unsafe fn SkipLintCheck(this: *const Self) -> bool {
        string::length(&raw const (*this).name_) > 0
            && *string::op_index_const(&raw const (*this).name_, 0) as u8 == b'_'
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockBindings_LocalLabel {
    pub manager_: *mut BindingsManager_LocalLabel,
    pub bindings_: vector_unique_ptr_Binding_LocalLabel,
}

impl rt::Destroy for BlockBindings_LocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut BlockBindings_LocalLabel) {
        let _hidden = rt::hide_thrown();
        BlockBindings_LocalLabel::dtor(this)
    }
}

impl BlockBindings_LocalLabel {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_unique_ptr_Binding_LocalLabel::dtor(&raw mut (*this).bindings_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockBindings_LocalValue {
    pub manager_: *mut BindingsManager_LocalValue,
    pub bindings_: vector_unique_ptr_Binding_LocalValue,
}

impl rt::Destroy for BlockBindings_LocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut BlockBindings_LocalValue) {
        let _hidden = rt::hide_thrown();
        BlockBindings_LocalValue::dtor(this)
    }
}

impl BlockBindings_LocalValue {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_unique_ptr_Binding_LocalValue::dtor(&raw mut (*this).bindings_); }
}

impl BlockBindings_LocalLabel {
    #[inline]
    pub unsafe fn new(manager: *mut BindingsManager_LocalLabel) -> Self {
        Self { manager_: manager, bindings_: vector_unique_ptr_Binding_LocalLabel::new() }
    }
}

impl BlockBindings_LocalValue {
    #[inline]
    pub unsafe fn new(manager: *mut BindingsManager_LocalValue) -> Self {
        Self { manager_: manager, bindings_: vector_unique_ptr_Binding_LocalValue::new() }
    }

    #[inline]
    pub unsafe fn Add(
        this: *mut Self,
        name: *mut string,
        value: *mut LocalValue,
        mark_as_used: bool,
    ) -> *mut Binding_LocalValue {
        rt::ok!(Self::ReportErrorIfAlreadyBound(this, name));
        let mut binding = make_unique_3448((*this).manager_, name, value);
        let _binding = rt::guard(&raw mut binding);
        let result: *mut Binding_LocalValue = binding.get();
        if mark_as_used {
            Binding_LocalValue::SetUsed(binding.op_arrow());
        }
        vector_unique_ptr_Binding_LocalValue::push_back(&raw mut (*this).bindings_, &raw mut binding);
        result
    }
}

impl BlockBindings_LocalLabel {
    #[inline]
    pub unsafe fn Add(
        this: *mut Self,
        name: *const Identifier,
        value: *mut LocalLabel,
        mark_as_used: bool,
    ) -> *mut Binding_LocalLabel {
        rt::ok!(Self::ReportErrorIfAlreadyBound(this, &raw const (*name).value));
        let mut binding = make_unique_841e((*this).manager_, name, value);
        let _binding = rt::guard(&raw mut binding);
        let result: *mut Binding_LocalLabel = binding.get();
        if mark_as_used {
            Binding_LocalLabel::SetUsed(binding.op_arrow());
        }
        vector_unique_ptr_Binding_LocalLabel::push_back(&raw mut (*this).bindings_, &raw mut binding);
        result
    }
}

impl BlockBindings_LocalValue {
    #[inline]
    pub unsafe fn Add_Identifier_ptr(
        this: *mut Self,
        name: *const Identifier,
        value: *mut LocalValue,
        mark_as_used: bool,
    ) -> *mut Binding_LocalValue {
        rt::ok!(Self::ReportErrorIfAlreadyBound(this, &raw const (*name).value));
        let mut binding = make_unique_310f((*this).manager_, name, value);
        let _binding = rt::guard(&raw mut binding);
        let result: *mut Binding_LocalValue = binding.get();
        if mark_as_used {
            Binding_LocalValue::SetUsed(binding.op_arrow());
        }
        vector_unique_ptr_Binding_LocalValue::push_back(&raw mut (*this).bindings_, &raw mut binding);
        result
    }
}

impl BlockBindings_LocalLabel {
    #[inline]
    pub unsafe fn ReportErrorIfAlreadyBound(this: *mut Self, name: *const string) {
        for binding in rt::each(
            vector_unique_ptr_Binding_LocalLabel::begin(&raw mut (*this).bindings_).__i_,
            vector_unique_ptr_Binding_LocalLabel::end(&raw mut (*this).bindings_).__i_,
        ) {
            if op_eq_i8_char_traits_i8_allocator_i8_string_ref(Binding_LocalLabel::name((*binding).op_arrow()), name) {
                {
                    ReportError_i8_array_ref_95f3(
                        c"redeclaration of name \"".as_ptr() as *const [i8; 24],
                        name,
                        c"\" in the same block is illegal, previous declaration at: ".as_ptr() as *const [i8; 58],
                        &mut Binding_LocalLabel::declaration_position((*binding).op_arrow()),
                    );
                    return rt::nothing();
                };
            }
        }
    }
}

impl BlockBindings_LocalValue {
    #[inline]
    pub unsafe fn ReportErrorIfAlreadyBound(this: *mut Self, name: *const string) {
        for binding in rt::each(
            vector_unique_ptr_Binding_LocalValue::begin(&raw mut (*this).bindings_).__i_,
            vector_unique_ptr_Binding_LocalValue::end(&raw mut (*this).bindings_).__i_,
        ) {
            if op_eq_i8_char_traits_i8_allocator_i8_string_ref(Binding_LocalValue::name((*binding).op_arrow()), name) {
                {
                    ReportError_i8_array_ref_95f3(
                        c"redeclaration of name \"".as_ptr() as *const [i8; 24],
                        name,
                        c"\" in the same block is illegal, previous declaration at: ".as_ptr() as *const [i8; 58],
                        &mut Binding_LocalValue::declaration_position((*binding).op_arrow()),
                    );
                    return rt::nothing();
                };
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalValue {
    pub value: optional_LocationReference,
    pub lazy: optional_function_fn,
    pub inaccessible_explanation: string,
}

impl rt::Destroy for LocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalValue) { LocalValue::dtor(this) }
}

impl LocalValue {
    #[inline]
    pub unsafe fn torque_ctor_LocalValue_ref_8a30b(this: *mut Self, p1: *const Self) {
        optional_LocationReference::__Cr_ctor_optional_LocationReference_ref_6d47f(
            &raw mut (*this).value,
            &raw const (*p1).value,
        );
        optional_function_fn::__Cr_ctor_optional_function_fn_ref_8dcaa(&raw mut (*this).lazy, &raw const (*p1).lazy);
        string::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).inaccessible_explanation,
            &raw const (*p1).inaccessible_explanation,
        );
    }

    #[inline]
    pub unsafe fn torque_ctor_LocalValue_ref_7c69e(this: *mut Self, p1: *mut Self) {
        optional_LocationReference::__Cr_ctor_optional_LocationReference_ref_88e62(
            &raw mut (*this).value,
            &raw mut (*p1).value,
        );
        optional_function_fn::__Cr_ctor_optional_function_fn_ref_f0e61(&raw mut (*this).lazy, &raw mut (*p1).lazy);
        string::__Cr_ctor_string_ref_c350e(
            &raw mut (*this).inaccessible_explanation,
            &raw mut (*p1).inaccessible_explanation,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).inaccessible_explanation);
        optional_function_fn::dtor(&raw mut (*this).lazy);
        optional_LocationReference::dtor(&raw mut (*this).value);
    }

    #[inline]
    pub unsafe fn ctor_LocationReference(this: *mut Self, reference: *mut LocationReference) {
        optional_LocationReference::ctor_LocationReference_0(&raw mut (*this).value, reference);
        (*this).lazy = optional_function_fn::new();
        string::ctor(&raw mut (*this).inaccessible_explanation);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, inaccessible_explanation: *mut string) {
        optional_LocationReference::ctor(&raw mut (*this).value);
        (*this).lazy = optional_function_fn::new();
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).inaccessible_explanation, inaccessible_explanation);
    }

    #[inline]
    pub unsafe fn ctor_function_fn(this: *mut Self, lazy: *mut __Cr_function_fn_c4f1c) {
        optional_LocationReference::ctor(&raw mut (*this).value);
        (*this).lazy = optional_function_fn::new_function_fn_0(lazy);
        string::ctor(&raw mut (*this).inaccessible_explanation);
    }

    #[inline]
    pub unsafe fn GetLocationReference(ret: *mut LocationReference, this: *mut Self, binding: *mut Binding_LocalValue) {
        if optional_LocationReference::to_bool(&raw const (*this).value) {
            let ref_: *const LocationReference = optional_LocationReference::op_deref(&raw mut (*this).value);
            if LocationReference::IsVariableAccess(ref_) {
                // Attach the binding to enable the never-assigned-to lint check.
                {
                    rt::temp!(t_1, VisitResult);
                    LocationReference::VariableAccess(
                        ret,
                        {
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(
                                t_1.p(),
                                LocationReference::GetVisitResult(ref_),
                            );
                            t_1.live()
                        },
                        optional_Binding_LocalValue_ptr::new_Binding_LocalValue_ptr_ref_0(binding),
                    );
                }
                return;
            }
            LocationReference::torque_ctor_LocationReference_ref_27d21(ret, ref_);
        } else if optional_function_fn::to_bool(&raw const (*this).lazy) {
            rt::ok!(__Cr_function_fn_c4f1c::call(ret, optional_function_fn::op_deref(&raw mut (*this).lazy)));
            return;
        } else {
            {
                rt::temp!(t_2, MessageBuilder);
                {
                    MessageBuilder::Throw({
                        Error_i8_array_ref_7a78(
                            t_2.p(),
                            c"Cannot access ".as_ptr() as *const [i8; 15],
                            Binding_LocalValue::name(binding),
                            c": ".as_ptr() as *const [i8; 3],
                            &raw mut (*this).inaccessible_explanation,
                        );
                        t_2.live()
                    });
                    return rt::nothing();
                }
            }
        }
    }

    #[inline]
    pub unsafe fn IsAccessibleNonLazy(this: *const Self) -> bool {
        __optional_storage_base_LocationReference::has_value(&raw const (*this).value.base.base.base.base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalLabel {
    pub block: *mut Block,
    pub parameter_types: vector_const_Type_ptr,
}

impl rt::Destroy for LocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalLabel) { LocalLabel::dtor(this) }
}

impl LocalLabel {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            block: (*p1).block,
            parameter_types: vector_const_Type_ptr::new_vector_const_Type_ptr_ref(&raw mut (*p1).parameter_types),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_const_Type_ptr::dtor(&raw mut (*this).parameter_types); }

    #[inline]
    pub unsafe fn new_Block_ptr(block: *mut Block, parameter_types: *mut vector_const_Type_ptr) -> Self {
        Self { block, parameter_types: vector_const_Type_ptr::new_vector_const_Type_ptr_ref(parameter_types) }
    }
}

impl Binding_LocalValue {
    #[inline]
    pub unsafe fn BindingTypeString(ret: *mut string, this: *const Self) {
        string::ctor_0(ret, c"Variable ".as_ptr(), rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn CheckWritten(this: *const Self) -> bool {
        // Do the check only for non-const variables and non struct types.
        let binding = *optional_Binding_LocalValue_ptr::__Cr_op_deref_42cbc(unordered_map_string_06d4::op_index(
            &raw mut (*(*this).manager_).current_bindings_,
            &raw const (*this).name_,
        ));
        if !LocalValue::IsAccessibleNonLazy(binding as *const LocalValue) {
            return false;
        }
        rt::large!(ref_, LocationReference);
        rt::ok!(LocalValue::GetLocationReference(ref_, binding as *mut LocalValue, binding));
        let _ref = rt::guard(ref_);
        if !LocationReference::IsVariableAccess(ref_) {
            return false;
        }
        !Type::StructSupertype(VisitResult::type_(LocationReference::GetVisitResult(ref_))).to_bool()
    }
}

impl Binding_LocalLabel {
    #[inline]
    pub unsafe fn BindingTypeString(ret: *mut string, this: *const Self) {
        string::ctor_0(ret, c"Label ".as_ptr(), rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn CheckWritten(this: *const Self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arguments {
    pub parameters: VisitResultVector,
    pub labels: vector_Binding_LocalLabel_ptr,
}

impl rt::Destroy for Arguments {
    #[inline(always)]
    unsafe fn destroy(this: *mut Arguments) { Arguments::dtor(this) }
}

impl Arguments {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { parameters: VisitResultVector::new(), labels: vector_Binding_LocalLabel_ptr::new() }
    }

    #[inline]
    pub unsafe fn new_Arguments_ref(p1: *mut Self) -> Self {
        Self {
            parameters: VisitResultVector::new_VisitResultVector_ref(&raw mut (*p1).parameters),
            labels: vector_Binding_LocalLabel_ptr::new_vector_Binding_LocalLabel_ptr_ref(&raw mut (*p1).labels),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        VisitResultVector::ctor(&raw mut (*this).parameters, &raw const (*p1).parameters);
        vector_Binding_LocalLabel_ptr::ctor(&raw mut (*this).labels, &raw const (*p1).labels);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Binding_LocalLabel_ptr::dtor(&raw mut (*this).labels);
        VisitResultVector::dtor(&raw mut (*this).parameters);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplementationVisitor {
    pub assembler_: optional_CfgAssembler,
    pub null_stream_: NullOStream,
    pub is_dry_run_: bool,
    // Just for allowing us to emit warnings. After visiting an Expression, if
    // that Expression is a bitfield load, plus an optional inversion or an
    // equality check with a constant, then that Expression will be present in
    // this map. The Identifier associated is the bitfield struct that contains
    // the value to load.
    pub bitfield_expressions_: unordered_map_9a6c,
    // For emitting warnings. Contains the current set of macros being inlined in
    // calls to InlineMacro.
    pub inlining_macros_: unordered_set_const_Macro_ptr,
    // The contents of the debug macros output files. These contain all Torque
    // macros that have been generated using the C++ backend with debug purpose.
    pub debug_macros_cc_: stringstream,
    pub debug_macros_h_: stringstream,
    pub output_type_: OutputType,
}

impl rt::Destroy for ImplementationVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImplementationVisitor) { ImplementationVisitor::dtor(this) }
}

impl ImplementationVisitor {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        optional_CfgAssembler::ctor(&raw mut (*this).assembler_);
        NullOStream::ctor(&raw mut (*this).null_stream_);
        (*this).bitfield_expressions_ = unordered_map_9a6c::new();
        (*this).inlining_macros_ = unordered_set_const_Macro_ptr::new();
        stringstream::ctor(&raw mut (*this).debug_macros_cc_);
        stringstream::ctor(&raw mut (*this).debug_macros_h_);
        (*this).output_type_ = output_type::kCSA;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        stringstream::dtor(&raw mut (*this).debug_macros_h_);
        stringstream::dtor(&raw mut (*this).debug_macros_cc_);
        unordered_set_const_Macro_ptr::dtor(&raw mut (*this).inlining_macros_);
        unordered_map_9a6c::dtor(&raw mut (*this).bitfield_expressions_);
        NullOStream::dtor(&raw mut (*this).null_stream_);
        optional_CfgAssembler::dtor(&raw mut (*this).assembler_);
    }

    #[inline]
    pub unsafe fn CheckInitializersWellformed_Field(
        this: *mut Self,
        aggregate_name: *const string,
        aggregate_fields: *const vector_Field,
        initializers: *const vector_NameAndExpression,
        ignore_first_field: bool,
    ) {
        let fields_offset = if ignore_first_field { 1i32 } else { 0i32 } as usize;
        let mut fields_size: usize = vector_Field::size(aggregate_fields).wrapping_sub(fields_offset);
        let mut i: usize = 0;
        while i < fields_size.min(vector_NameAndExpression::size(initializers)) {
            let field_name: *const string =
                &raw const (*vector_Field::op_index_const(aggregate_fields, i.wrapping_add(fields_offset)))
                    .name_and_type
                    .name;
            let found_name = (*vector_NameAndExpression::op_index_const(initializers, i)).name;
            if !op_eq_i8_char_traits_i8_allocator_i8_string_ref(field_name, &raw const (*found_name).value) {
                {
                    rt::temp!(t_1, MessageBuilder);
                    {
                        MessageBuilder::Throw(MessageBuilder::Position(
                            {
                                Error_i8_array_ref_ece4(
                                    t_1.p(),
                                    c"Expected field name \"".as_ptr() as *const [i8; 22],
                                    field_name,
                                    c"\" instead of \"".as_ptr() as *const [i8; 15],
                                    &raw mut (*found_name).value,
                                    c"\"".as_ptr() as *const [i8; 2],
                                );
                                t_1.live()
                            },
                            (*found_name).base.pos,
                        ));
                        return rt::nothing();
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        if fields_size != vector_NameAndExpression::size(initializers) {
            {
                ReportError_i8_array_ref_1b08(
                    c"expected ".as_ptr() as *const [i8; 10],
                    &raw mut fields_size,
                    c" initializers for ".as_ptr() as *const [i8; 19],
                    aggregate_name,
                    c" found ".as_ptr() as *const [i8; 8],
                    &mut vector_NameAndExpression::size(initializers),
                );
                return rt::nothing();
            };
        }
    }

    #[inline]
    pub unsafe fn Visit_TypeswitchStatement_ptr(this: *mut Self, stmt: *mut TypeswitchStatement) -> *const Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

// A BindingsManagersScope has to be active for local bindings to be created.
// Shadowing an existing BindingsManagersScope by creating a new one hides all
// existing bindings while the additional BindingsManagersScope is active.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplementationVisitor_BindingsManagersScope {
    pub value_bindings_manager: ContextualVariable_6d75_Scope,
    pub label_bindings_manager: ContextualVariable_b6f4_Scope,
}

impl rt::Destroy for ImplementationVisitor_BindingsManagersScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImplementationVisitor_BindingsManagersScope) {
        ImplementationVisitor_BindingsManagersScope::dtor(this)
    }
}

impl ImplementationVisitor_BindingsManagersScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ContextualVariable_6d75_Scope::ctor(&raw mut (*this).value_bindings_manager);
        ContextualVariable_b6f4_Scope::ctor(&raw mut (*this).label_bindings_manager);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ContextualVariable_b6f4_Scope::dtor(&raw mut (*this).label_bindings_manager);
        ContextualVariable_6d75_Scope::dtor(&raw mut (*this).value_bindings_manager);
    }
}

impl ImplementationVisitor {
    #[inline]
    pub unsafe fn SetDryRun(this: *mut Self, is_dry_run: bool) { (*this).is_dry_run_ = is_dry_run; }
}

// {StackScope} records the stack height at creation time and reconstructs it
// when being destructed by emitting a {DeleteRangeInstruction}, except for
// the slots protected by {StackScope::Yield}. Calling {Yield(v)} deletes all
// slots above the initial stack height except for the slots of {v}, which are
// moved to form the only slots above the initial height and marks them to
// survive destruction of the {StackScope}. A typical pattern is the
// following:
//
// VisitResult result;
// {
//   StackScope stack_scope(this);
//   // ... create temporary slots ...
//   result = stack_scope.Yield(surviving_slots);
// }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplementationVisitor_StackScope {
    pub visitor_: *mut ImplementationVisitor,
    pub base_: BottomOffset,
    pub closed_: bool,
}

impl rt::Destroy for ImplementationVisitor_StackScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImplementationVisitor_StackScope) {
        let _hidden = rt::hide_thrown();
        ImplementationVisitor_StackScope::dtor(this)
    }
}

impl ImplementationVisitor_StackScope {
    #[inline]
    pub unsafe fn new(visitor: *mut ImplementationVisitor) -> Self {
        let mut this = Self { visitor_: visitor, base_: rt::room!(BottomOffset), closed_: false };
        this.base_ =
            Stack_const_Type_ptr::AboveTop(CfgAssembler::CurrentStack(ImplementationVisitor::assembler(this.visitor_)));
        this
    }

    #[inline]
    pub unsafe fn Yield(ret: *mut VisitResult, this: *mut Self, result: *mut VisitResult) {
        (*this).closed_ = true;
        if !VisitResult::IsOnStack(result) {
            if !rt::ok!(CfgAssembler::CurrentBlockIsComplete(ImplementationVisitor::assembler((*this).visitor_))) {
                rt::ok!(CfgAssembler::DropTo(ImplementationVisitor::assembler((*this).visitor_), (*this).base_));
            }
            VisitResult::torque_ctor_VisitResult_ref_8bba7(ret, result);
            return;
        }
        rt::ok!(CfgAssembler::DropTo(
            ImplementationVisitor::assembler((*this).visitor_),
            (*VisitResult::stack_range(result)).end()
        ));
        rt::ok!(CfgAssembler::DeleteRange(
            ImplementationVisitor::assembler((*this).visitor_),
            StackRange::new((*this).base_, (*VisitResult::stack_range(result)).begin())
        ));
        (*this).base_ = Stack_const_Type_ptr::AboveTop(CfgAssembler::CurrentStack(ImplementationVisitor::assembler(
            (*this).visitor_,
        )));
        VisitResult::ctor_Type_ptr_StackRange(
            ret,
            VisitResult::type_(result),
            CfgAssembler::TopRange(
                ImplementationVisitor::assembler((*this).visitor_),
                (*VisitResult::stack_range(result)).Size(),
            ),
        );
    }

    #[inline]
    pub unsafe fn Close(this: *mut Self) {
        (*this).closed_ = true;
        if !rt::ok!(CfgAssembler::CurrentBlockIsComplete(ImplementationVisitor::assembler((*this).visitor_))) {
            rt::ok!(CfgAssembler::DropTo(ImplementationVisitor::assembler((*this).visitor_), (*this).base_));
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).closed_ {
            rt::ok!(Self::Close(this), rt::uncaught());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplementationVisitor_BreakContinueActivator {
    pub break_binding_: Binding_LocalLabel,
    pub continue_binding_: Binding_LocalLabel,
}

impl rt::Destroy for ImplementationVisitor_BreakContinueActivator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImplementationVisitor_BreakContinueActivator) {
        let _hidden = rt::hide_thrown();
        ImplementationVisitor_BreakContinueActivator::dtor(this)
    }
}

impl ImplementationVisitor_BreakContinueActivator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Binding_LocalLabel::dtor(&raw mut (*this).continue_binding_);
        Binding_LocalLabel::dtor(&raw mut (*this).break_binding_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, break_block: *mut Block, continue_block: *mut Block) {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, vector_const_Type_ptr);
            rt::temp!(t_3, LocalLabel);
            Binding_LocalLabel::ctor_LocalLabel(
                &raw mut (*this).break_binding_,
                ContextualVariable_b6f4::Get(),
                {
                    string::ctor_0(t_1.p(), *kBreakLabelName.p(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
                {
                    *t_3.p() = LocalLabel::new_Block_ptr(break_block, {
                        *t_2.p() = vector_const_Type_ptr::new();
                        t_2.live()
                    });
                    t_3.live()
                },
            );
        }
        {
            rt::temp!(t_4, string);
            rt::temp!(t_5, vector_const_Type_ptr);
            rt::temp!(t_6, LocalLabel);
            Binding_LocalLabel::ctor_LocalLabel(
                &raw mut (*this).continue_binding_,
                ContextualVariable_b6f4::Get(),
                {
                    string::ctor_0(t_4.p(), *kContinueLabelName.p(), rt::zeroed!(allocator_i8));
                    t_4.live()
                },
                {
                    *t_6.p() = LocalLabel::new_Block_ptr(continue_block, {
                        *t_5.p() = vector_const_Type_ptr::new();
                        t_5.live()
                    });
                    t_6.live()
                },
            );
        }
    }
}

impl ImplementationVisitor {
    #[inline]
    pub unsafe fn GenerateCall(
        ret: *mut VisitResult,
        this: *mut Self,
        callable_name: *mut string,
        parameters: *mut Arguments,
        specialization_types: *const vector_const_Type_ptr,
        tail_call: bool,
    ) {
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, QualifiedName);
            rt::temp!(t_3, Arguments);
            rt::ok!(Self::GenerateCall_QualifiedName_ref(
                ret,
                this,
                {
                    QualifiedName::ctor(t_1.p(), {
                        string::__Cr_ctor_string_ref_c350e(t_2.p(), callable_name);
                        t_2.live()
                    });
                    t_1.live()
                },
                {
                    *t_3.p() = Arguments::new_Arguments_ref(parameters);
                    t_3.live()
                },
                specialization_types,
                tail_call
            ));
        }
    }

    #[inline]
    pub unsafe fn csa_ccfile(this: *mut Self) -> *mut ostream {
        let streams = *ContextualVariable_5d6f::Get();
        if !streams.is_null() {
            match (*this).output_type_ {
                output_type::kCSA => return (&raw mut (*streams).csa_ccfile as *mut u8).add(16) as *mut ostream,
                output_type::kCCDebug => return (&raw mut (*this).debug_macros_cc_ as *mut u8).add(16) as *mut ostream,
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        &raw mut (*this).null_stream_ as *mut ostream
    }

    #[inline]
    pub unsafe fn csa_headerfile(this: *mut Self) -> *mut ostream {
        let streams = *ContextualVariable_5d6f::Get();
        if !streams.is_null() {
            match (*this).output_type_ {
                output_type::kCSA => return (&raw mut (*streams).csa_headerfile as *mut u8).add(16) as *mut ostream,
                output_type::kCCDebug => return (&raw mut (*this).debug_macros_h_ as *mut u8).add(16) as *mut ostream,
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        &raw mut (*this).null_stream_ as *mut ostream
    }

    #[inline]
    pub unsafe fn rust_file(this: *mut Self) -> *mut ostream {
        let streams = *ContextualVariable_5d6f::Get();
        if !streams.is_null() {
            return (&raw mut (*streams).rust_file as *mut u8).add(16) as *mut ostream;
        }
        &raw mut (*this).null_stream_ as *mut ostream
    }

    #[inline]
    pub unsafe fn assembler(this: *mut Self) -> *mut CfgAssembler {
        optional_CfgAssembler::op_deref(&raw mut (*this).assembler_)
    }

    #[inline]
    pub unsafe fn SetReturnValue(this: *mut Self, return_value: *mut VisitResult) {
        let current_return_value: *mut optional_VisitResult = ContextualVariable_6175::Get();
        optional_VisitResult::op_assign_VisitResult_0(current_return_value, return_value);
    }

    #[inline]
    pub unsafe fn GetAndClearReturnValue(ret: *mut VisitResult, this: *mut Self) {
        VisitResult::torque_ctor_VisitResult_ref_dcf38(
            ret,
            optional_VisitResult::op_deref(ContextualVariable_6175::Get()),
        );
        let _return_value = rt::guard(ret);
        optional_VisitResult::op_assign(ContextualVariable_6175::Get(), nullopt);
        _return_value.forget();
    }

    #[inline]
    pub unsafe fn WriteFile(this: *mut Self, file: *const string, content: *const string) {
        if (*this).is_dry_run_ {
            return;
        }
        ReplaceFileContentsIfDifferent(file, content);
    }

    #[inline]
    pub unsafe fn TryGetSourceForBitfieldExpression(this: *const Self, expr: *const Expression) -> *const Identifier {
        let it = unordered_map_9a6c::find(&raw const (*this).bitfield_expressions_, &raw const expr);
        if op_eq___hash_map_const_iterator_9ba8_ref(
            it,
            unordered_map_9a6c::end(&raw const (*this).bitfield_expressions_),
        ) {
            return std::ptr::null::<Identifier>();
        }
        (*it.op_arrow()).second
    }

    #[inline]
    pub unsafe fn PropagateBitfieldMark(this: *mut Self, original: *const Expression, derived: *const Expression) {
        let source = Self::TryGetSourceForBitfieldExpression(this, original);
        if !source.is_null() {
            *unordered_map_9a6c::__Cr_op_index_Expression_ptr_ref_02e07(
                &raw mut (*this).bitfield_expressions_,
                &raw const derived,
            ) = source;
        }
    }
}
