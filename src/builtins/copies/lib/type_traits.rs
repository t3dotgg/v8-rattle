// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/invoke.h

use crate::lib::functional::function_3;
use crate::lib::type_traits::__invoke_void_return_wrapper;
use crate::lib::utility::pair;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::builtins_array_gen::{
    CloneElementsOfFixedArrayClosure, GenerateArrayPrototypePushImplClosure,
    GenerateCreateObjectFromSlowBoilerplateHelperImplClosure,
};
use crate::src::builtins::builtins_async_generator_gen::GenerateAsyncGeneratorReturnImplClosure;
use crate::src::builtins::builtins_async_iterator_gen::{
    AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure,
    AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2,
    AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3,
    GenerateAsyncFromSyncIteratorPrototypeNextImplClosure, GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure,
    GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure,
};
use crate::src::builtins::builtins_collections_gen::{
    AddConstructorEntriesFromSetClosure, BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure,
    BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2, FindKeyIndexForInsertionClosure,
    FindKeyIndexForKeyClosure, GenerateWeakCollectionSetImplClosure, GenerateWeakMapPrototypeGetOrInsertImplClosure,
    LoadAndNormalizeFixedArrayElementClosure,
};
use crate::src::builtins::builtins_constructor_gen::{
    GenerateConstructBaselineImplClosure, GenerateConstructForwardAllArgsBaselineImplClosure,
    GenerateConstructForwardAllArgsWithFeedbackImplClosure, GenerateConstructWithFeedbackImplClosure,
    GenerateConstructWithSpreadBaselineImplClosure, GenerateConstructWithSpreadWithFeedbackImplClosure,
};
use crate::src::builtins::builtins_internal_gen::{
    GetPropertyAssemblerGenerateGetPropertyImplClosure, GetPropertyAssemblerGenerateGetPropertyImplClosure_2,
    GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure,
    GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2,
    SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure,
    SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2,
};
use crate::src::builtins::builtins_intl_gen::{
    GenerateStringToLowerCaseIntlImplClosure, GenerateWasmStringToLowerCaseIntlImplClosure,
};
use crate::src::builtins::builtins_microtask_queue_gen::RunPromiseHookClosure;
use crate::src::builtins::builtins_number_gen::{
    GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure,
    GenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure,
    GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure,
    GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure,
    GenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure,
    GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure,
};
use crate::src::builtins::builtins_object_gen::{
    GenerateObjectAssignImplClosure, ObjectToStringAssemblerGenerateObjectToStringImplClosure,
    ObjectToStringAssemblerGenerateObjectToStringImplClosure_2,
    ObjectToStringAssemblerGenerateObjectToStringImplClosure_3,
};
use crate::src::builtins::builtins_regexp_gen::{
    ConstructNewResultFromMatchInfoClosure, FlatSubject, RegExpBuiltinsAssemblerRegExpInitializeClosure,
    RegExpBuiltinsAssemblerRegExpInitializeClosure_2, RegExpBuiltinsAssemblerRegExpInitializeClosure_3,
    RegExpBuiltinsAssemblerRegExpInitializeClosure_4, RegExpMatchGlobalClosure, ReplaceMatchesClosure,
};
use crate::src::builtins::builtins_string_gen::{
    AllocateConsStringClosure, AllocateConsStringClosure_2, GenerateStringPrototypeMatchAllImplClosure,
    GenerateStringPrototypeReplaceImplClosure, GenerateStringPrototypeSplitImplClosure,
    StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure,
    StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2,
};
use crate::src::builtins::copies::src::codegen::code_stub_assembler::{CopyRangeClosureObject, CopyRangeClosureSmi};
use crate::src::builtins::setup_builtins_internal::SetupBuiltinsInternalClosure;
use crate::src::codegen::code_stub_assembler::{
    BuildAppendJSArrayClosure, CallIteratorNextClosure, CheckClosure,
    CodeStubAssemblerGetFunctionContextSlotInitialValueClosure,
    CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2, CodeStubAssemblerHasPropertyClosure,
    CodeStubAssemblerHasPropertyClosure_2, CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure,
    CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2, CodeStubAssemblerLoadFastPropertiesClosure,
    CodeStubAssemblerLoadFastPropertiesClosure_2, CodeStubAssemblerLoadMapBackPointerClosure,
    CodeStubAssemblerLoadMapBackPointerClosure_2, CodeStubAssemblerToLengthInlineClosure,
    CodeStubAssemblerToLengthInlineClosure_2, CodeStubAssemblerToNumberInlineClosure,
    CodeStubAssemblerToNumberInlineClosure_2, CopyToFixedArrayWithHolesClosure, ForOfNextHelperClosure,
    GenerateBinaryOpAndTryPatchCodeClosure, GenerateUnaryOpAndTryPatchCodeClosure, GetResultValueForHoleClosure,
    MoveElementsClosure,
};
use crate::src::codegen::tnode::{Float64T, Int32T, IntPtrT, TNode};
use crate::src::codegen::turboshaft_builtins_assembler::TaggedToWord32OrBigIntImplClosure;
use crate::src::compiler::code_assembler::{CodeAssemblerCheckedNode, CodeAssemblerLabel, TypedCodeAssemblerVariable};
use crate::src::compiler::turboshaft::index::{V, Word32};
use crate::src::handles::handles::Handle_2;
use crate::src::ic::accessor_assembler::{
    AccessorAssemblerLazyLoadICParametersClosure, AccessorAssemblerLazyLoadICParametersClosure_2,
    AccessorAssemblerLazyLoadICParametersClosure_3, ExitPointClosure, GenerateCloneObjectICSlowClosure,
    HandleLoadFieldClosure, HandleStoreFieldAndReturnClosure, HandleStoreICProtoHandlerClosure, LoadICFieldClosure,
    StoreICFrequentHandlerClosure,
};
use crate::src::ic::binary_op_assembler::{
    BinaryOpAssemblerGenerateDivideWithFeedbackClosure, BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2,
    BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure,
    BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2, BinaryOpAssemblerGenerateModulusWithFeedbackClosure,
    BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2, BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure,
    BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2, BinaryOpAssemblerGenerateSubtractWithFeedbackClosure,
    BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2, MakeVectorSlotFeedbackUpdaterClosure,
};
use crate::src::ic::unary_op_assembler::NegateClosure;
use crate::src::interpreter::interpreter_assembler::CallJSWithSpreadAndDispatchClosure;
use crate::src::interpreter::interpreter_generator::{BinaryOpWithFeedbackWithoutDispatchClosure, GenerateImplClosure};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, ContextCell, NativeContext};
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::union::{JSAny, JSAnyNotSmi, JSPrototype, Number, Union};
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __invoke_clone_elements_of_fixed_array_closure(
    __args: Ptr<CloneElementsOfFixedArrayClosure>,
    __args_2: TNode<IntPtrT>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_generate_create_object_from_slow_boilerplate_helper_impl_closure(
    __args: Ptr<GenerateCreateObjectFromSlowBoilerplateHelperImplClosure>,
    __args_2: TNode<IntPtrT>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_generate_array_prototype_push_impl_closure(
    __args: Ptr<GenerateArrayPrototypePushImplClosure>,
    __args_2: TNode<JSAny>,
) {
    __args.call(TNode::from_t_node_js_any(__args_2));
}

#[inline]
pub unsafe fn __invoke_generate_async_generator_return_impl_closure(
    __args: Ptr<GenerateAsyncGeneratorReturnImplClosure>,
    __args_2: TNode<NativeContext>,
) -> pair<TNode<JSFunction>, TNode<JSFunction>> {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_generate_async_from_sync_iterator_method_closure_generate_async_from_sync_iterator_method_closure(
    __args: Ptr<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3>,
) -> TNode<ReadOnly<Undefined>> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_generate_async_from_sync_iterator_method_closure_generate_async_from_sync_iterator_method_closure_2(
    __args: Ptr<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2>,
) -> TNode<JSFunction> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_generate_async_from_sync_iterator_prototype_next_impl_closure(
    __args: Ptr<GenerateAsyncFromSyncIteratorPrototypeNextImplClosure>,
    __args_2: TNode<JSReceiver>,
) -> TNode<Object> {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_generate_async_from_sync_iterator_prototype_return_impl_closure(
    __args: Ptr<GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure>,
    __args_2: TNode<NativeContext>,
    __args_3: TNode<JSPromise>,
    __args_4: TNode<JSReceiver>,
    __args_5: Ptr<CodeAssemblerLabel>,
) {
    __args.call(__args_2, __args_3, __args_4, __args_5);
}

#[inline]
pub unsafe fn __invoke_generate_async_from_sync_iterator_prototype_throw_impl_closure(
    __args: Ptr<GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure>,
    __args_2: TNode<NativeContext>,
    __args_3: TNode<JSPromise>,
    __args_4: TNode<JSReceiver>,
    __args_5: Ptr<CodeAssemblerLabel>,
) {
    __args.call(__args_2, __args_3, __args_4, __args_5);
}

#[inline]
pub unsafe fn __invoke_generate_async_from_sync_iterator_method_closure_js_receiver(
    __args: Ptr<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure>,
    __args_2: TNode<JSReceiver>,
) -> TNode<JSAny> {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_add_constructor_entries_from_fast_js_array_closure(
    __args: Ptr<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure>,
    __args_2: TNode<IntPtrT>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_add_constructor_entries_from_fast_js_array_closure_2(
    __args: Ptr<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2>,
    __args_2: TNode<IntPtrT>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_find_key_index_for_insertion_closure(
    __args: Ptr<FindKeyIndexForInsertionClosure>,
    __args_2: TNode<Object>,
    __args_3: Ptr<CodeAssemblerLabel>,
) {
    __args.call(__args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_find_key_index_for_key_closure(
    __args: Ptr<FindKeyIndexForKeyClosure>,
    __args_2: TNode<Object>,
    __args_3: Ptr<CodeAssemblerLabel>,
) {
    __args.call(__args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_generate_weak_collection_set_impl_closure(
    __args: Ptr<GenerateWeakCollectionSetImplClosure>,
    __args_2: TNode<EphemeronHashTable>,
    __args_3: TNode<IntPtrT>,
    __args_4: TNode<JSAny>,
) {
    __args.call(__args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_generate_weak_map_prototype_get_or_insert_impl_closure(
    __args: Ptr<GenerateWeakMapPrototypeGetOrInsertImplClosure>,
    __args_2: TNode<EphemeronHashTable>,
    __args_3: TNode<IntPtrT>,
    __args_4: TNode<JSAny>,
) {
    __args.call(__args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_load_and_normalize_fixed_array_element_closure(
    __args: Ptr<LoadAndNormalizeFixedArrayElementClosure>,
) -> TNode<ReadOnly<Undefined>> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_add_constructor_entries_from_set_closure(
    __args: Ptr<AddConstructorEntriesFromSetClosure>,
    __args_2: TNode<IntPtrT>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_generate_construct_with_spread_baseline_impl_closure(
    __args: Ptr<GenerateConstructWithSpreadBaselineImplClosure>,
) -> TNode<FeedbackVector> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_generate_construct_with_spread_with_feedback_impl_closure(
    __args: Ptr<GenerateConstructWithSpreadWithFeedbackImplClosure>,
) -> TNode<FeedbackVector> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_generate_construct_forward_all_args_baseline_impl_closure(
    __args: Ptr<GenerateConstructForwardAllArgsBaselineImplClosure>,
) -> TNode<FeedbackVector> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_generate_construct_forward_all_args_with_feedback_impl_closure(
    __args: Ptr<GenerateConstructForwardAllArgsWithFeedbackImplClosure>,
) -> TNode<FeedbackVector> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_generate_construct_baseline_impl_closure(
    __args: Ptr<GenerateConstructBaselineImplClosure>,
) -> TNode<FeedbackVector> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_generate_construct_with_feedback_impl_closure(
    __args: Ptr<GenerateConstructWithFeedbackImplClosure>,
) -> TNode<FeedbackVector> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_set_or_copy_data_properties_closure(
    __args: Ptr<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure>,
    __args_2: TNode<Name>,
    __args_3: Ptr<function_3<TNode<Object>>>,
) {
    __args.call(__args_2, Ptr::to(&mut rt::scoped(function_3::new_move(__args_3)).0));
}

#[inline]
pub unsafe fn __invoke_set_or_copy_data_properties_closure_2(
    __args: Ptr<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2>,
    __args_2: TNode<Name>,
    __args_3: Ptr<function_3<TNode<Object>>>,
) {
    __args.call(__args_2, Ptr::to(&mut rt::scoped(function_3::new_move(__args_3)).0));
}

#[inline]
pub unsafe fn __invoke_generate_get_property_impl_closure_name(
    __args: Ptr<GetPropertyAssemblerGenerateGetPropertyImplClosure>,
    __args_2: TNode<JSAnyNotSmi>,
    __args_3: TNode<JSAnyNotSmi>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<Name>,
    __args_7: Ptr<CodeAssemblerLabel>,
    __args_8: Ptr<CodeAssemblerLabel>,
) {
    __args.call(__args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
}

#[inline]
pub unsafe fn __invoke_generate_get_property_impl_closure_int_ptr_t(
    __args: Ptr<GetPropertyAssemblerGenerateGetPropertyImplClosure_2>,
    __args_2: TNode<JSAnyNotSmi>,
    __args_3: TNode<JSAnyNotSmi>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<IntPtrT>,
    __args_7: Ptr<CodeAssemblerLabel>,
    __args_8: Ptr<CodeAssemblerLabel>,
) {
    __args.call(__args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
}

#[inline]
pub unsafe fn __invoke_generate_get_property_with_receiver_impl_closure_name(
    __args: Ptr<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure>,
    __args_2: TNode<JSAnyNotSmi>,
    __args_3: TNode<JSAnyNotSmi>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<Name>,
    __args_7: Ptr<CodeAssemblerLabel>,
    __args_8: Ptr<CodeAssemblerLabel>,
) {
    __args.call(__args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
}

#[inline]
pub unsafe fn __invoke_generate_get_property_with_receiver_impl_closure_int_ptr_t(
    __args: Ptr<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2>,
    __args_2: TNode<JSAnyNotSmi>,
    __args_3: TNode<JSAnyNotSmi>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<IntPtrT>,
    __args_7: Ptr<CodeAssemblerLabel>,
    __args_8: Ptr<CodeAssemblerLabel>,
) {
    __args.call(__args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
}

#[inline]
pub unsafe fn __invoke_generate_wasm_string_to_lower_case_intl_impl_closure(
    __args: Ptr<GenerateWasmStringToLowerCaseIntlImplClosure>,
    __args_2: TNode<JSAny>,
) {
    __args.call(TNode::from_t_node_js_any(__args_2));
}

#[inline]
pub unsafe fn __invoke_generate_string_to_lower_case_intl_impl_closure(
    __args: Ptr<GenerateStringToLowerCaseIntlImplClosure>,
    __args_2: TNode<JSAny>,
) {
    __args.call(TNode::from_t_node_js_any(__args_2));
}

#[inline]
pub unsafe fn __invoke_run_promise_hook_closure(
    __args: Ptr<RunPromiseHookClosure>,
) -> CodeAssemblerCheckedNode<Object, true> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_generate_add_lhs_is_string_constant_internalize_trampoline_impl_closure(
    __args: Ptr<GenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure>,
) -> TNode<FeedbackVector> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_generate_add_rhs_is_string_constant_internalize_trampoline_impl_closure(
    __args: Ptr<GenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure>,
) -> TNode<FeedbackVector> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_generate_add_lhs_is_string_constant_internalize_with_feedback_impl_closure(
    __args: Ptr<GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure>,
) -> TNode<FeedbackVector> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_generate_add_rhs_is_string_constant_internalize_with_feedback_impl_closure(
    __args: Ptr<GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure>,
) -> TNode<FeedbackVector> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_generate_add_lhs_is_string_constant_internalize_baseline_impl_closure(
    __args: Ptr<GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure>,
) -> TNode<FeedbackVector> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_generate_add_rhs_is_string_constant_internalize_baseline_impl_closure(
    __args: Ptr<GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure>,
) -> TNode<FeedbackVector> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_generate_object_to_string_impl_closure(
    __args: Ptr<ObjectToStringAssemblerGenerateObjectToStringImplClosure>,
) -> TNode<ReadOnly<InternalizedString>> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_generate_object_to_string_impl_closure_2(
    __args: Ptr<ObjectToStringAssemblerGenerateObjectToStringImplClosure_2>,
) -> TNode<ReadOnly<InternalizedString>> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_generate_object_to_string_impl_closure_3(
    __args: Ptr<ObjectToStringAssemblerGenerateObjectToStringImplClosure_3>,
) -> TNode<ReadOnly<InternalizedString>> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_generate_object_assign_impl_closure(
    __args: Ptr<GenerateObjectAssignImplClosure>,
    __args_2: TNode<JSAny>,
) {
    __args.call(TNode::from_t_node_js_any(__args_2));
}

#[inline]
pub unsafe fn __invoke_regexp_initialize_closure(
    __args: Ptr<RegExpBuiltinsAssemblerRegExpInitializeClosure_3>,
) -> TNode<ReadOnly<InternalizedString>> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_regexp_initialize_closure_2(
    __args: Ptr<RegExpBuiltinsAssemblerRegExpInitializeClosure>,
) -> TNode<String> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_regexp_initialize_closure_3(
    __args: Ptr<RegExpBuiltinsAssemblerRegExpInitializeClosure_4>,
) -> TNode<ReadOnly<InternalizedString>> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_regexp_initialize_closure_4(
    __args: Ptr<RegExpBuiltinsAssemblerRegExpInitializeClosure_2>,
) -> TNode<String> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_regexp_match_global_closure(__args: Ptr<RegExpMatchGlobalClosure>, __args_2: Ptr<FlatSubject>) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_replace_matches_closure(__args: Ptr<ReplaceMatchesClosure>, __args_2: Ptr<FlatSubject>) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_construct_new_result_from_match_info_closure(
    __args: Ptr<ConstructNewResultFromMatchInfoClosure>,
    __args_2: Ptr<FlatSubject>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_generate_string_from_char_code_impl_closure(
    __args: Ptr<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure>,
    __args_2: TNode<JSAny>,
) {
    __args.call(TNode::from_t_node_js_any(__args_2));
}

#[inline]
pub unsafe fn __invoke_generate_string_from_char_code_impl_closure_2(
    __args: Ptr<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2>,
    __args_2: TNode<JSAny>,
) {
    __args.call(TNode::from_t_node_js_any(__args_2));
}

#[inline]
pub unsafe fn __invoke_generate_string_prototype_replace_impl_closure(
    __args: Ptr<GenerateStringPrototypeReplaceImplClosure>,
    __args_2: TNode<Object>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_generate_string_prototype_match_all_impl_closure(
    __args: Ptr<GenerateStringPrototypeMatchAllImplClosure>,
    __args_2: TNode<Object>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_generate_string_prototype_split_impl_closure(
    __args: Ptr<GenerateStringPrototypeSplitImplClosure>,
    __args_2: TNode<Object>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_allocate_cons_string_closure_2(__args: Ptr<AllocateConsStringClosure>) -> TNode<ReadOnly<Map>> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_allocate_cons_string_closure(__args: Ptr<AllocateConsStringClosure_2>) -> TNode<ReadOnly<Map>> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_setup_builtins_internal_closure(
    __args: Ptr<SetupBuiltinsInternalClosure>,
    __args_2: Builtin,
    __args_3: Handle_2<Code>,
) {
    __args.call(__args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_to_number_inline_closure(
    __args: Ptr<CodeStubAssemblerToNumberInlineClosure_2>,
) -> CodeAssemblerCheckedNode<Object, true> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_to_number_inline_closure_2(
    __args: Ptr<CodeStubAssemblerToNumberInlineClosure>,
) -> CodeAssemblerCheckedNode<Object, true> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_to_length_inline_closure(__args: Ptr<CodeStubAssemblerToLengthInlineClosure>) -> TNode<Smi> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_to_length_inline_closure_2(
    __args: Ptr<CodeStubAssemblerToLengthInlineClosure_2>,
) -> CodeAssemblerCheckedNode<Object, true> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_generate_binary_op_and_try_patch_code_closure(
    __args: Ptr<GenerateBinaryOpAndTryPatchCodeClosure>,
    __args_2: TNode<Smi>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_generate_unary_op_and_try_patch_code_closure(
    __args: Ptr<GenerateUnaryOpAndTryPatchCodeClosure>,
    __args_2: TNode<Smi>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_check_closure(
    __args: Ptr<CheckClosure>,
    __args_2: Ptr<CodeAssemblerLabel>,
    __args_3: Ptr<CodeAssemblerLabel>,
) {
    __args.call(__args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_has_property_closure_name(
    __args: Ptr<CodeStubAssemblerHasPropertyClosure_2>,
    __args_2: TNode<JSAnyNotSmi>,
    __args_3: TNode<JSAnyNotSmi>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<Name>,
    __args_7: Ptr<CodeAssemblerLabel>,
    __args_8: Ptr<CodeAssemblerLabel>,
) {
    __args.call(
        TNode::from_t_node_js_any_not_smi(__args_2),
        TNode::from_t_node_js_any_not_smi(__args_3),
        __args_4,
        __args_5,
        __args_6,
        __args_7,
        __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_has_property_closure_int_ptr_t(
    __args: Ptr<CodeStubAssemblerHasPropertyClosure>,
    __args_2: TNode<JSAnyNotSmi>,
    __args_3: TNode<JSAnyNotSmi>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<IntPtrT>,
    __args_7: Ptr<CodeAssemblerLabel>,
    __args_8: Ptr<CodeAssemblerLabel>,
) {
    __args.call(
        TNode::from_t_node_js_any_not_smi(__args_2),
        TNode::from_t_node_js_any_not_smi(__args_3),
        __args_4,
        __args_5,
        __args_6,
        __args_7,
        __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_get_result_value_for_hole_closure(
    __args: Ptr<GetResultValueForHoleClosure>,
) -> TNode<ReadOnly<Undefined>> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_call_iterator_next_closure(
    __args: Ptr<CallIteratorNextClosure>,
) -> CodeAssemblerCheckedNode<Object, true> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_for_of_next_helper_closure(
    __args: Ptr<ForOfNextHelperClosure>,
) -> CodeAssemblerCheckedNode<Object, true> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_load_fast_properties_closure(
    __args: Ptr<CodeStubAssemblerLoadFastPropertiesClosure>,
) -> TNode<ReadOnly<FixedArray>> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_load_fast_properties_closure_2(
    __args: Ptr<CodeStubAssemblerLoadFastPropertiesClosure_2>,
) -> CodeAssemblerCheckedNode<Object, true> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_load_map_back_pointer_closure(
    __args: Ptr<CodeStubAssemblerLoadMapBackPointerClosure>,
) -> TNode<HeapObject> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_load_map_back_pointer_closure_2(
    __args: Ptr<CodeStubAssemblerLoadMapBackPointerClosure_2>,
) -> TNode<ReadOnly<Undefined>> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_get_function_context_slot_initial_value_closure(
    __args: Ptr<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure>,
) -> TNode<ReadOnly<ContextCell>> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_get_function_context_slot_initial_value_closure_2(
    __args: Ptr<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2>,
) -> TNode<ReadOnly<Undefined>> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_build_append_js_array_closure(__args: Ptr<BuildAppendJSArrayClosure>, __args_2: TNode<JSAny>) {
    __args.call(TNode::from_t_node_js_any(__args_2));
}

#[inline]
pub unsafe fn __invoke_copy_to_fixed_array_with_holes_closure(
    __args: Ptr<CopyToFixedArrayWithHolesClosure>,
) -> TNode<ReadOnly<FixedArray>> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_move_elements_closure(
    __args: Ptr<MoveElementsClosure>,
    __args_2: TNode<HeapObject>,
    __args_3: TNode<IntPtrT>,
) {
    __args.call(__args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_copy_range_closure(__args: Ptr<CopyRangeClosureSmi>, __args_2: TNode<IntPtrT>) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_copy_range_closure_2(__args: Ptr<CopyRangeClosureObject>, __args_2: TNode<IntPtrT>) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_is_prototype_typed_array_prototype_closure(
    __args: Ptr<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2>,
) -> TNode<JSPrototype> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_is_prototype_typed_array_prototype_closure_2(
    __args: Ptr<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure>,
) -> TNode<ReadOnly<Null>> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_tagged_to_word32_or_bigint_impl_closure(
    __args: Ptr<TaggedToWord32OrBigIntImplClosure>,
) -> V<Word32> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_handle_store_ic_proto_handler_closure(
    __args: Ptr<HandleStoreICProtoHandlerClosure>,
    __args_2: TNode<Code>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_handle_store_field_and_return_closure(
    __args: Ptr<HandleStoreFieldAndReturnClosure>,
) -> TNode<JSObject> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_store_ic_frequent_handler_closure(
    __args: Ptr<StoreICFrequentHandlerClosure>,
) -> TNode<JSObject> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_load_ic_field_closure(
    __args: Ptr<LoadICFieldClosure>,
) -> CodeAssemblerCheckedNode<Object, true> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_handle_load_field_closure(__args: Ptr<HandleLoadFieldClosure>) -> TNode<JSObject> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_generate_clone_object_ic_slow_closure(
    __args: Ptr<GenerateCloneObjectICSlowClosure>,
    __args_2: TNode<Name>,
    __args_3: Ptr<function_3<TNode<Object>>>,
) {
    __args.call(__args_2, Ptr::to(&mut rt::scoped(function_3::new_move(__args_3)).0));
}

#[inline]
pub unsafe fn __invoke_lazy_load_ic_parameters_closure(
    __args: Ptr<AccessorAssemblerLazyLoadICParametersClosure>,
) -> TNode<TaggedIndex> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_lazy_load_ic_parameters_closure_2(
    __args: Ptr<AccessorAssemblerLazyLoadICParametersClosure_2>,
) -> TNode<Context> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_lazy_load_ic_parameters_closure_3(
    __args: Ptr<AccessorAssemblerLazyLoadICParametersClosure_3>,
) -> TNode<Object> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_exit_point_closure(__args: Ptr<ExitPointClosure>, __args_2: TNode<Object>) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_generate_subtract_with_feedback_closure_smi(
    __args: Ptr<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure>,
    __args_2: TNode<Smi>,
    __args_3: TNode<Smi>,
    __args_4: Ptr<TypedCodeAssemblerVariable<Smi>>,
) -> TNode<Number> {
    __args.call(__args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_generate_subtract_with_feedback_closure_float64_t(
    __args: Ptr<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2>,
    __args_2: TNode<Float64T>,
    __args_3: TNode<Float64T>,
) -> TNode<Float64T> {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_generate_multiply_with_feedback_closure_smi(
    __args: Ptr<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure>,
    __args_2: TNode<Smi>,
    __args_3: TNode<Smi>,
    __args_4: Ptr<TypedCodeAssemblerVariable<Smi>>,
) -> TNode<Number> {
    __args.call(__args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_generate_multiply_with_feedback_closure_float64_t(
    __args: Ptr<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2>,
    __args_2: TNode<Float64T>,
    __args_3: TNode<Float64T>,
) -> TNode<Float64T> {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_generate_divide_with_feedback_closure_smi(
    __args: Ptr<BinaryOpAssemblerGenerateDivideWithFeedbackClosure>,
    __args_2: TNode<Smi>,
    __args_3: TNode<Smi>,
    __args_4: Ptr<TypedCodeAssemblerVariable<Smi>>,
) -> TNode<Object> {
    __args.call(__args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_generate_divide_with_feedback_closure_float64_t(
    __args: Ptr<BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2>,
    __args_2: TNode<Float64T>,
    __args_3: TNode<Float64T>,
) -> TNode<Float64T> {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_generate_modulus_with_feedback_closure_smi(
    __args: Ptr<BinaryOpAssemblerGenerateModulusWithFeedbackClosure>,
    __args_2: TNode<Smi>,
    __args_3: TNode<Smi>,
    __args_4: Ptr<TypedCodeAssemblerVariable<Smi>>,
) -> TNode<Number> {
    __args.call(__args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_generate_modulus_with_feedback_closure_float64_t(
    __args: Ptr<BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2>,
    __args_2: TNode<Float64T>,
    __args_3: TNode<Float64T>,
) -> TNode<Float64T> {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_generate_exponentiate_with_feedback_closure_smi(
    __args: Ptr<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure>,
    __args_2: TNode<Smi>,
    __args_3: TNode<Smi>,
    __args_4: Ptr<TypedCodeAssemblerVariable<Smi>>,
) -> TNode<HeapNumber> {
    __args.call(__args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_generate_exponentiate_with_feedback_closure_float64_t(
    __args: Ptr<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2>,
    __args_2: TNode<Float64T>,
    __args_3: TNode<Float64T>,
) -> TNode<Float64T> {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_make_vector_slot_feedback_updater_closure(
    __args: Ptr<MakeVectorSlotFeedbackUpdaterClosure>,
    __args_2: TNode<Smi>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_negate_closure(
    __args: Ptr<NegateClosure>,
    __args_2: TNode<Context>,
    __args_3: TNode<HeapObject>,
) -> TNode<BigInt> {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_call_js_with_spread_and_dispatch_closure(
    __args: Ptr<CallJSWithSpreadAndDispatchClosure>,
) -> CodeAssemblerCheckedNode<Object, true> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_binary_op_with_feedback_without_dispatch_closure(
    __args: Ptr<BinaryOpWithFeedbackWithoutDispatchClosure>,
) -> TNode<Union<FeedbackVector, Undefined>> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_generate_impl_closure(
    __args: Ptr<GenerateImplClosure>,
) -> CodeAssemblerCheckedNode<Object, true> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_fn(__args: Ptr<function_3<TNode<Name>>>) -> TNode<Name> { __args.call() }

impl __invoke_void_return_wrapper<TNode<HeapObject>> {
    #[inline]
    pub unsafe fn __call(__args: Ptr<CodeStubAssemblerLoadFastPropertiesClosure>) -> TNode<HeapObject> {
        TNode::from_t_node_fixed_array_read_only(__invoke_load_fast_properties_closure(__args))
    }

    #[inline]
    pub unsafe fn __call_heap_object(
        __args: Ptr<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure>,
    ) -> TNode<HeapObject> {
        TNode::from_t_node_null_read_only(__invoke_is_prototype_typed_array_prototype_closure_2(__args))
    }

    #[inline]
    pub unsafe fn __call_heap_object_t_node(
        __args: Ptr<NegateClosure>,
        __args_2: TNode<Context>,
        __args_3: TNode<HeapObject>,
    ) -> TNode<HeapObject> {
        TNode::from_t_node_bigint(__invoke_negate_closure(__args, __args_2, __args_3))
    }
}

impl __invoke_void_return_wrapper<TNode<Object>> {
    #[inline]
    pub unsafe fn __call_object(
        __args: Ptr<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure>,
    ) -> TNode<Object> {
        TNode::from_t_node_context_cell_read_only(__invoke_get_function_context_slot_initial_value_closure(__args))
    }
}

#[inline]
pub unsafe fn __invoke_r_load_fast_properties_closure(
    __args: Ptr<CodeStubAssemblerLoadFastPropertiesClosure>,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__call(__args)
}

#[inline]
pub unsafe fn __invoke_r_is_prototype_typed_array_prototype_closure(
    __args: Ptr<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure>,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__call_heap_object(__args)
}

#[inline]
pub unsafe fn __invoke_r_negate_closure(
    __args: Ptr<NegateClosure>,
    __args_2: TNode<Context>,
    __args_3: TNode<HeapObject>,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__call_heap_object_t_node(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_get_function_context_slot_initial_value_closure(
    __args: Ptr<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure>,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__call_object(__args)
}
