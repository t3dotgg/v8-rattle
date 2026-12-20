//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/comparison.h, third_party/libc++/src/include/__optional/optional.h

use crate::lib::functional::function;
use crate::lib::memory::{__construct_at_3, __construct_at_ptr_12, __construct_at_ptr_ptr_2};
use crate::lib::optional::{
    OptionalCopyAssignBaseDefinitionLocation, OptionalCopyAssignBaseFalse, OptionalCopyAssignBaseFn_19,
    OptionalCopyAssignBaseGenericType, OptionalCopyAssignBaseI32Pair, OptionalCopyAssignBaseLocalLabel,
    OptionalCopyAssignBaseStringBasicString, OptionalCopyAssignBaseStringStack, OptionalCopyAssignBaseTypePtrStack,
    OptionalCopyBaseAnnotationParameter, OptionalCopyBaseBitField, OptionalCopyBaseCfgAssembler,
    OptionalCopyBaseDefinitionLocation, OptionalCopyBaseFnFunction_19, OptionalCopyBaseGenericType,
    OptionalCopyBaseImplicitParameters, OptionalCopyBaseIncludeGuardScope, OptionalCopyBaseLocalLabel,
    OptionalCopyBaseLocationReference, OptionalCopyBaseNameAndType, OptionalCopyBaseParseResult,
    OptionalCopyBaseSourceFileMap, OptionalCopyBaseStringStack, OptionalCopyBaseTorqueMessage,
    OptionalCopyBaseTypeConstraint, OptionalCopyBaseTypeExpression, OptionalCopyBaseTypePtrStack,
    OptionalCopyBaseTypePtrVector, OptionalCopyBaseUsizeTuple, OptionalCopyBaseVisitResult, OptionalDefinitionLocation,
    OptionalDestructBaseI32Pair, OptionalDestructBaseStringStack, OptionalDestructBaseTrue, OptionalFn_19,
    OptionalGenericType, OptionalLocalLabel, OptionalMoveAssignBaseDefinitionLocation, OptionalMoveAssignBaseFalse,
    OptionalMoveAssignBaseFn_19, OptionalMoveAssignBaseGenericType, OptionalMoveAssignBaseLocalLabel,
    OptionalMoveAssignBaseStringBasicString, OptionalMoveAssignBaseStringStack, OptionalMoveAssignBaseTypePtrStack,
    OptionalMoveBaseAnnotationParameter, OptionalMoveBaseBitField, OptionalMoveBaseBuiltinKind,
    OptionalMoveBaseCfgAssembler, OptionalMoveBaseDefinitionLocationStack, OptionalMoveBaseFnFunction_19,
    OptionalMoveBaseGenericTypeSpecializationKey, OptionalMoveBaseImplicitParameters,
    OptionalMoveBaseIncludeGuardScope, OptionalMoveBaseLocalLabelBinding, OptionalMoveBaseLocationReference,
    OptionalMoveBaseNameAndType, OptionalMoveBaseObjectSlotKind, OptionalMoveBaseParseResult,
    OptionalMoveBaseSourceFileMap, OptionalMoveBaseSpecializationDeclaration, OptionalMoveBaseStorageCategory,
    OptionalMoveBaseStringStack, OptionalMoveBaseTorqueMessage, OptionalMoveBaseTypeConstraint,
    OptionalMoveBaseTypeExpressionPtrVector, OptionalMoveBaseTypePtrStack, OptionalMoveBaseTypePtrVector,
    OptionalMoveBaseUsizeTuple, OptionalMoveBaseVisitResult, OptionalStorageBaseAggregateType,
    OptionalStorageBaseAnnotationParameter, OptionalStorageBaseBitField, OptionalStorageBaseBuiltinKind,
    OptionalStorageBaseCallable, OptionalStorageBaseCallable_2, OptionalStorageBaseCfgAssembler,
    OptionalStorageBaseClassFieldIndexInfo, OptionalStorageBaseDefinitionLocationStack,
    OptionalStorageBaseFnFunction_19, OptionalStorageBaseGenericTypeSpecializationKey, OptionalStorageBaseI32Pair,
    OptionalStorageBaseImplicitParameters, OptionalStorageBaseIncludeGuardScope, OptionalStorageBaseLocalLabelBinding,
    OptionalStorageBaseLocationReference, OptionalStorageBaseNameAndType, OptionalStorageBaseObjectSlotKind,
    OptionalStorageBaseParseResult, OptionalStorageBaseSourceFileMap, OptionalStorageBaseSourcePosition,
    OptionalStorageBaseSpecializationDeclaration, OptionalStorageBaseStorageCategory,
    OptionalStorageBaseStringBasicString, OptionalStorageBaseStringStack, OptionalStorageBaseTorqueMessage,
    OptionalStorageBaseTypeConstraint, OptionalStorageBaseTypeExpressionPtrVector, OptionalStorageBaseTypePtr,
    OptionalStorageBaseTypePtrStack, OptionalStorageBaseTypePtrVector, OptionalStorageBaseUsizeTuple,
    OptionalStorageBaseVisitResult, OptionalStringBasicString, OptionalStringStack, OptionalTypePtrStack,
    __optional_copy_assign_base, __optional_copy_base, __optional_destruct_base, __optional_move_assign_base,
    __throw_bad_optional_access, nullopt_t, optional, optional_2,
};
use crate::lib::string::{basic_string, eq};
use crate::lib::tuple::TupleStringBasicStringUsize;
use crate::lib::utility::{IN_PLACE, in_place_t, pair};
use crate::lib::vector::{VectorTypeConstraint, VectorTypeExpression, VectorTypePtrAllocator};
use crate::src::torque::ast::{AnnotationParameter, ClassFieldIndexInfo, ImplicitParameters, SpecializationDeclaration};
use crate::src::torque::cfg::CfgAssembler;
use crate::src::torque::copies::lib::memory::__construct_at_callable;
use crate::src::torque::cpp_builder::{File, IncludeGuardScope};
use crate::src::torque::declarable::{BuiltinKind, Callable, GenericType};
use crate::src::torque::earley_parser::ParseResult;
use crate::src::torque::implementation_visitor::{Binding, BindingsManager, LocalLabel, LocationReference};
use crate::src::torque::instructions::DefinitionLocation;
use crate::src::torque::layout_loader::StorageCategory;
use crate::src::torque::source_positions::{SourceFileMap, SourcePosition};
use crate::src::torque::types::{
    AggregateType, BitField, NameAndType, ObjectSlotKind, SpecializationKey, StructType, Type, VisitResult,
};
use crate::src::torque::utils::{Stack, StackRange, TorqueMessage};
use rt::offset_of;

// [optional.relops] Relational operators

#[inline]
pub unsafe fn eq_type(__x: *const optional<*const Type>, __y: *const optional<*const Type>) -> bool {
    if (*__x).to_bool() != (*__y).to_bool() {
        return false;
    }
    if !(*__x).to_bool() {
        return true;
    }
    *optional::<*const Type>::deref(__x) == *optional::<*const Type>::deref(__y)
}

#[inline]
pub unsafe fn eq_string(__x: *const OptionalStringBasicString, __y: *const OptionalStringBasicString) -> bool {
    if OptionalStringBasicString::to_bool(__x) != OptionalStringBasicString::to_bool(__y) {
        return false;
    }
    if !OptionalStringBasicString::to_bool(__x) {
        return true;
    }
    eq(OptionalStringBasicString::deref(__x), OptionalStringBasicString::deref(__y))
}

#[inline]
pub unsafe fn eq_stack_range(__x: *const optional<StackRange>, __y: *const optional<StackRange>) -> bool {
    if optional::<StackRange>::to_bool_2(__x) != optional::<StackRange>::to_bool_2(__y) {
        return false;
    }
    if !optional::<StackRange>::to_bool_2(__x) {
        return true;
    }
    (*optional::<StackRange>::deref_2(__x)).eq(*optional::<StackRange>::deref_2(__y))
}

#[inline]
pub unsafe fn ne(__x: *const optional<*const Type>, __y: *const optional<*const Type>) -> bool {
    if (*__x).to_bool() != (*__y).to_bool() {
        return true;
    }
    if !(*__x).to_bool() {
        return false;
    }
    *optional::<*const Type>::deref(__x) != *optional::<*const Type>::deref(__y)
}

#[inline]
pub unsafe fn ne_struct_type(__x: *const optional<*const StructType>, __v: *const *const Type) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional::<*const StructType>::deref(__x) as *const Type != *__v;
    }
    true
}

impl OptionalDestructBaseStringStack {
    #[inline]
    pub unsafe fn destroy_string_stack(this: *mut Self) {
        if (*this).__engaged {
            Stack::<basic_string<i8>>::destroy_string(&raw mut (*this).__val);
        }
    }

    #[inline]
    pub unsafe fn reset_string(this: *mut Self) {
        if (*this).__engaged {
            Stack::<basic_string<i8>>::destroy_string(&raw mut (*this).__val);
            (*this).__engaged = false;
        }
    }
}

impl __optional_destruct_base<VectorTypePtrAllocator> {
    #[inline]
    pub unsafe fn reset_type(this: *mut Self) {
        if (*this).__engaged {
            VectorTypePtrAllocator::destroy_3(&raw mut (*this).__val);
            (*this).__engaged = false;
        }
    }
}

impl rt::Destroy for __optional_destruct_base<function<*mut LocationReference>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<function<*mut LocationReference>>) {
        __optional_destruct_base::<function<*mut LocationReference>>::destroy(this)
    }
}

impl rt::Destroy for __optional_destruct_base<TupleStringBasicStringUsize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<TupleStringBasicStringUsize>) {
        __optional_destruct_base::<TupleStringBasicStringUsize>::destroy_3(this)
    }
}

impl rt::Destroy for __optional_destruct_base<VectorTypePtrAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<VectorTypePtrAllocator>) {
        __optional_destruct_base::<VectorTypePtrAllocator>::destroy_7(this)
    }
}

impl rt::Destroy for __optional_destruct_base<VectorTypeConstraint> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<VectorTypeConstraint>) {
        __optional_destruct_base::<VectorTypeConstraint>::destroy_7(this)
    }
}

impl rt::Destroy for __optional_destruct_base<VectorTypeExpression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<VectorTypeExpression>) {
        __optional_destruct_base::<VectorTypeExpression>::destroy_7(this)
    }
}

impl rt::Destroy for __optional_destruct_base<AnnotationParameter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<AnnotationParameter>) {
        __optional_destruct_base::<AnnotationParameter>::destroy(this)
    }
}

impl rt::Destroy for __optional_destruct_base<Binding<LocalLabel>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<Binding<LocalLabel>>) {
        let _hidden = rt::hide_thrown();
        __optional_destruct_base::<Binding<LocalLabel>>::destroy(this)
    }
}

impl rt::Destroy for __optional_destruct_base<BitField> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<BitField>) {
        __optional_destruct_base::<BitField>::destroy(this)
    }
}

impl rt::Destroy for __optional_destruct_base<CfgAssembler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<CfgAssembler>) {
        __optional_destruct_base::<CfgAssembler>::destroy(this)
    }
}

impl rt::Destroy for __optional_destruct_base<ImplicitParameters> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<ImplicitParameters>) {
        __optional_destruct_base::<ImplicitParameters>::destroy(this)
    }
}

impl rt::Destroy for __optional_destruct_base<LocationReference> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<LocationReference>) {
        __optional_destruct_base::<LocationReference>::destroy(this)
    }
}

impl rt::Destroy for __optional_destruct_base<NameAndType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<NameAndType>) {
        __optional_destruct_base::<NameAndType>::destroy(this)
    }
}

impl rt::Destroy for __optional_destruct_base<ParseResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<ParseResult>) {
        __optional_destruct_base::<ParseResult>::destroy(this)
    }
}

impl rt::Destroy for __optional_destruct_base<SourceFileMap> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<SourceFileMap>) {
        __optional_destruct_base::<SourceFileMap>::destroy(this)
    }
}

impl rt::Destroy for __optional_destruct_base<SpecializationKey<GenericType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<SpecializationKey<GenericType>>) {
        __optional_destruct_base::<SpecializationKey<GenericType>>::destroy(this)
    }
}

impl rt::Destroy for __optional_destruct_base<Stack<*const Type>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<Stack<*const Type>>) {
        __optional_destruct_base::<Stack<*const Type>>::destroy(this)
    }
}

impl rt::Destroy for OptionalDestructBaseStringStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalDestructBaseStringStack) {
        OptionalDestructBaseStringStack::destroy_string_stack(this)
    }
}

impl rt::Destroy for __optional_destruct_base<Stack<DefinitionLocation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<Stack<DefinitionLocation>>) {
        __optional_destruct_base::<Stack<DefinitionLocation>>::destroy(this)
    }
}

impl rt::Destroy for __optional_destruct_base<TorqueMessage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<TorqueMessage>) {
        __optional_destruct_base::<TorqueMessage>::destroy(this)
    }
}

impl rt::Destroy for __optional_destruct_base<VisitResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<VisitResult>) {
        __optional_destruct_base::<VisitResult>::destroy(this)
    }
}

impl rt::Destroy for __optional_destruct_base<IncludeGuardScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<IncludeGuardScope>) {
        let _hidden = rt::hide_thrown();
        __optional_destruct_base::<IncludeGuardScope>::destroy(this)
    }
}

impl OptionalDestructBaseTrue<StorageCategory> {
    #[inline]
    pub unsafe fn new_storage_category() -> Self { Self { __val: StorageCategory::Tagged, __engaged: false } }
}

impl OptionalDestructBaseTrue<BuiltinKind> {
    #[inline]
    pub unsafe fn new_builtin_kind() -> Self { Self { __val: BuiltinKind::Stub, __engaged: false } }
}

impl OptionalDestructBaseTrue<ObjectSlotKind> {
    #[inline]
    pub unsafe fn new_object_slot_kind() -> Self { Self { __val: ObjectSlotKind::NoPointer, __engaged: false } }
}

impl OptionalDestructBaseTrue<*const SpecializationDeclaration> {
    #[inline]
    pub unsafe fn with_in_place_t_specialization_declaration(
        p1: in_place_t,
        __args: *mut SpecializationDeclaration,
    ) -> Self {
        Self { __val: __args, __engaged: true }
    }
}

impl OptionalStorageBaseSpecializationDeclaration {
    #[inline]
    pub unsafe fn with_in_place_t_and_specialization_declaration(
        p1: in_place_t,
        p2: *mut SpecializationDeclaration,
    ) -> Self {
        Self {
            base:
                OptionalDestructBaseTrue::<*const SpecializationDeclaration>::with_in_place_t_specialization_declaration(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseStorageCategory {
    #[inline]
    pub unsafe fn new_storage_category() -> Self {
        Self {
            base: OptionalDestructBaseTrue::<StorageCategory>::new_storage_category(),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseBuiltinKind {
    #[inline]
    pub unsafe fn new_builtin_kind() -> Self {
        Self { base: OptionalDestructBaseTrue::<BuiltinKind>::new_builtin_kind(), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBaseObjectSlotKind {
    #[inline]
    pub unsafe fn new_object_slot_kind() -> Self {
        Self { base: OptionalDestructBaseTrue::<ObjectSlotKind>::new_object_slot_kind(), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBaseStringStack {
    #[inline]
    pub unsafe fn destroy_string_stack(this: *mut Self) {
        OptionalDestructBaseStringStack::destroy_string_stack(this as *mut OptionalDestructBaseStringStack);
    }

    #[inline]
    pub unsafe fn __assign_from_string_stack_optional_move_assign_base(
        this: *mut Self,
        __opt: *mut OptionalMoveAssignBaseStringStack,
    ) {
        if (*this).base.__engaged == Self::has_value_2(__opt as *const Self) {
            if (*this).base.__engaged {
                Stack::<basic_string<i8>>::assign_move(&raw mut (*this).base.__val, Self::__get_3(__opt as *mut Self));
            }
        } else if (*this).base.__engaged {
            OptionalDestructBaseStringStack::reset_string(this as *mut OptionalDestructBaseStringStack);
        } else {
            Self::__construct_10::<*mut Stack<basic_string<i8>>>(this, Self::__get_3(__opt as *mut Self));
        }
    }
}

impl OptionalStorageBaseCallable {
    #[inline]
    pub unsafe fn __construct_callable(this: *mut Self, __args: *mut Callable) {
        __construct_at_callable(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_from_callable(this: *mut Self, __opt: *mut optional<*mut Callable>) {
        if (*__opt).base.base.base.base.base.has_value() {
            Self::__construct_callable(
                this,
                *OptionalStorageBaseCallable_2::__get_4(__opt as *mut OptionalStorageBaseCallable_2),
            );
        }
    }
}

impl OptionalStorageBaseLocalLabelBinding {
    #[inline]
    pub unsafe fn __construct_local_label(
        this: *mut Self,
        __args: *mut BindingsManager<LocalLabel>,
        __args_2: *const i8,
        __args_3: *mut LocalLabel,
    ) {
        __construct_at_3::<
            Binding<LocalLabel>,
            *mut BindingsManager<LocalLabel>,
            *const i8,
            *mut LocalLabel,
            *mut BindingsManager<LocalLabel>,
            *const *const i8,
            LocalLabel,
        >(&raw mut (*this).base.__val, __args, __args_2, __args_3);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseSourcePosition {
    #[inline]
    pub unsafe fn __construct_source_position(this: *mut Self, __args: *mut SourcePosition) {
        __construct_at_ptr_12::<SourcePosition>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseIncludeGuardScope {
    #[inline]
    pub unsafe fn __construct_file(this: *mut Self, __args: *mut File, __args_2: *mut basic_string<i8>) {
        __construct_at_ptr_ptr_2::<IncludeGuardScope, *mut File, *mut basic_string<i8>, *mut File, basic_string<i8>>(
            &raw mut (*this).base.__val,
            __args,
            __args_2,
        );
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseFnFunction_19 {
    #[inline]
    pub unsafe fn __construct_from_fn_fn_function(this: *mut Self, __opt: *const OptionalCopyBaseFnFunction_19) {
        if Self::has_value_2(__opt as *const Self) {
            Self::__construct_10::<*const function<*mut LocationReference>>(
                this,
                Self::__get_const_2(__opt as *const Self),
            );
        }
    }
}

impl OptionalStorageBaseI32Pair {
    #[inline]
    pub unsafe fn __assign_from_i32(this: *mut Self, __opt: *const OptionalCopyAssignBaseI32Pair) {
        if (*this).base.__engaged == (*__opt).base.base.base.has_value() {
            if (*this).base.__engaged {
                pair::<i32, i32>::assign(
                    &raw mut (*this).base.__val,
                    Self::__get_const(&raw const (*__opt).base.base.base),
                );
            }
        } else if (*this).base.__engaged {
            OptionalDestructBaseI32Pair::reset(this as *mut OptionalDestructBaseI32Pair);
        } else {
            Self::__construct_11(this, *Self::__get_const(&raw const (*__opt).base.base.base));
        }
    }
}

impl OptionalStorageBaseStringBasicString {
    #[inline]
    pub unsafe fn __assign_from_string___optional_copy_assign_base(
        this: *mut Self,
        __opt: *const OptionalCopyAssignBaseStringBasicString,
    ) {
        if (*this).base.__engaged == Self::has_value_2(&raw const (*__opt).base.base.base) {
            if (*this).base.__engaged {
                <basic_string<i8>>::assign_str_str_2(
                    &raw mut (*this).base.__val,
                    Self::__get_const_2(&raw const (*__opt).base.base.base),
                );
            }
        } else if (*this).base.__engaged {
            __optional_destruct_base::<basic_string<i8>>::reset(
                this as *mut __optional_destruct_base<basic_string<i8>>,
            );
        } else {
            Self::__construct_13::<*const basic_string<i8>>(
                this,
                Self::__get_const_2(&raw const (*__opt).base.base.base),
            );
        }
    }
}

impl OptionalStorageBaseTypePtrVector {
    #[inline]
    pub unsafe fn __assign_from_type(
        this: *mut Self,
        __opt: *mut OptionalMoveAssignBaseFalse<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector>,
    ) {
        if (*this).base.__engaged == Self::has_value_2(__opt as *const Self) {
            if (*this).base.__engaged {
                VectorTypePtrAllocator::assign_move_vector_move(
                    &raw mut (*this).base.__val,
                    Self::__get_3(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged {
            __optional_destruct_base::<VectorTypePtrAllocator>::reset_type(
                this as *mut __optional_destruct_base<VectorTypePtrAllocator>,
            );
        } else {
            Self::__construct_10::<*mut VectorTypePtrAllocator>(this, Self::__get_3(__opt as *mut Self));
        }
    }
}

impl rt::Destroy for OptionalStorageBaseFnFunction_19 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseFnFunction_19) { OptionalStorageBaseFnFunction_19::destroy(this) }
}

impl rt::Destroy for OptionalStorageBaseUsizeTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseUsizeTuple) { OptionalStorageBaseUsizeTuple::destroy_3(this) }
}

impl rt::Destroy for OptionalStorageBaseTypePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseTypePtrVector) { OptionalStorageBaseTypePtrVector::destroy_7(this) }
}

impl rt::Destroy for OptionalStorageBaseTypeConstraint {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseTypeConstraint) {
        OptionalStorageBaseTypeConstraint::destroy_7(this)
    }
}

impl rt::Destroy for OptionalStorageBaseTypeExpressionPtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseTypeExpressionPtrVector) {
        OptionalStorageBaseTypeExpressionPtrVector::destroy_7(this)
    }
}

impl rt::Destroy for OptionalStorageBaseAnnotationParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseAnnotationParameter) {
        OptionalStorageBaseAnnotationParameter::destroy(this)
    }
}

impl rt::Destroy for OptionalStorageBaseLocalLabelBinding {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseLocalLabelBinding) {
        let _hidden = rt::hide_thrown();
        OptionalStorageBaseLocalLabelBinding::destroy(this)
    }
}

impl rt::Destroy for OptionalStorageBaseBitField {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseBitField) { OptionalStorageBaseBitField::destroy(this) }
}

impl rt::Destroy for OptionalStorageBaseCfgAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseCfgAssembler) { OptionalStorageBaseCfgAssembler::destroy(this) }
}

impl rt::Destroy for OptionalStorageBaseImplicitParameters {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseImplicitParameters) {
        OptionalStorageBaseImplicitParameters::destroy(this)
    }
}

impl rt::Destroy for OptionalStorageBaseLocationReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseLocationReference) {
        OptionalStorageBaseLocationReference::destroy(this)
    }
}

impl rt::Destroy for OptionalStorageBaseNameAndType {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseNameAndType) { OptionalStorageBaseNameAndType::destroy(this) }
}

impl rt::Destroy for OptionalStorageBaseParseResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseParseResult) { OptionalStorageBaseParseResult::destroy(this) }
}

impl rt::Destroy for OptionalStorageBaseSourceFileMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseSourceFileMap) { OptionalStorageBaseSourceFileMap::destroy(this) }
}

impl rt::Destroy for OptionalStorageBaseGenericTypeSpecializationKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseGenericTypeSpecializationKey) {
        OptionalStorageBaseGenericTypeSpecializationKey::destroy(this)
    }
}

impl rt::Destroy for OptionalStorageBaseTypePtrStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseTypePtrStack) { OptionalStorageBaseTypePtrStack::destroy(this) }
}

impl rt::Destroy for OptionalStorageBaseStringStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseStringStack) {
        OptionalStorageBaseStringStack::destroy_string_stack(this)
    }
}

impl rt::Destroy for OptionalStorageBaseDefinitionLocationStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseDefinitionLocationStack) {
        OptionalStorageBaseDefinitionLocationStack::destroy(this)
    }
}

impl rt::Destroy for OptionalStorageBaseTorqueMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseTorqueMessage) { OptionalStorageBaseTorqueMessage::destroy(this) }
}

impl rt::Destroy for OptionalStorageBaseVisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseVisitResult) { OptionalStorageBaseVisitResult::destroy(this) }
}

impl rt::Destroy for OptionalStorageBaseIncludeGuardScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseIncludeGuardScope) {
        let _hidden = rt::hide_thrown();
        OptionalStorageBaseIncludeGuardScope::destroy(this)
    }
}

impl __optional_copy_base<*const SpecializationDeclaration> {
    #[inline]
    pub unsafe fn with_in_place_t_and_specialization_declaration(
        p1: in_place_t,
        p2: *mut SpecializationDeclaration,
    ) -> Self {
        Self {
            base: OptionalStorageBaseSpecializationDeclaration::with_in_place_t_and_specialization_declaration(p1, p2),
        }
    }
}

impl __optional_copy_base<StorageCategory> {
    #[inline]
    pub unsafe fn new_storage_category() -> Self {
        Self { base: OptionalStorageBaseStorageCategory::new_storage_category() }
    }
}

impl __optional_copy_base<BuiltinKind> {
    #[inline]
    pub unsafe fn new_builtin_kind() -> Self { Self { base: OptionalStorageBaseBuiltinKind::new_builtin_kind() } }
}

impl __optional_copy_base<ObjectSlotKind> {
    #[inline]
    pub unsafe fn new_object_slot_kind() -> Self {
        Self { base: OptionalStorageBaseObjectSlotKind::new_object_slot_kind() }
    }
}

impl OptionalCopyBaseStringStack {
    #[inline]
    pub unsafe fn destroy_string_stack(this: *mut Self) {
        OptionalStorageBaseStringStack::destroy_string_stack(this as *mut OptionalStorageBaseStringStack);
    }
}

impl OptionalCopyBaseFnFunction_19 {
    #[inline]
    pub unsafe fn construct_copy_fn(this: *mut Self, __opt: *const Self) {
        let made = OptionalStorageBaseFnFunction_19::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(OptionalStorageBaseFnFunction_19, base.__engaged) + size_of::<bool>(),
        );

        OptionalStorageBaseFnFunction_19::__construct_from_fn_fn_function(
            this as *mut OptionalStorageBaseFnFunction_19,
            __opt,
        );
    }
}

impl OptionalCopyBaseLocationReference {
    #[inline]
    pub unsafe fn construct_copy_location_reference(this: *mut Self, __opt: *const Self) {
        OptionalStorageBaseLocationReference::construct(this as *mut OptionalStorageBaseLocationReference);

        OptionalStorageBaseLocationReference::__construct_from_optional_copy_base(
            this as *mut OptionalStorageBaseLocationReference,
            __opt,
        );
    }
}

impl rt::Destroy for OptionalCopyBaseFnFunction_19 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseFnFunction_19) { OptionalCopyBaseFnFunction_19::destroy(this) }
}

impl rt::Destroy for OptionalCopyBaseUsizeTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseUsizeTuple) { OptionalCopyBaseUsizeTuple::destroy_3(this) }
}

impl rt::Destroy for OptionalCopyBaseTypePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseTypePtrVector) { OptionalCopyBaseTypePtrVector::destroy_7(this) }
}

impl rt::Destroy for OptionalCopyBaseTypeConstraint {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseTypeConstraint) { OptionalCopyBaseTypeConstraint::destroy_7(this) }
}

impl rt::Destroy for OptionalCopyBaseTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseTypeExpression) { OptionalCopyBaseTypeExpression::destroy_7(this) }
}

impl rt::Destroy for OptionalCopyBaseAnnotationParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseAnnotationParameter) {
        OptionalCopyBaseAnnotationParameter::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyBaseLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseLocalLabel) {
        let _hidden = rt::hide_thrown();
        OptionalCopyBaseLocalLabel::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyBaseBitField {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseBitField) { OptionalCopyBaseBitField::destroy(this) }
}

impl rt::Destroy for OptionalCopyBaseCfgAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseCfgAssembler) { OptionalCopyBaseCfgAssembler::destroy(this) }
}

impl rt::Destroy for OptionalCopyBaseImplicitParameters {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseImplicitParameters) {
        OptionalCopyBaseImplicitParameters::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyBaseLocationReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseLocationReference) { OptionalCopyBaseLocationReference::destroy(this) }
}

impl rt::Destroy for OptionalCopyBaseNameAndType {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseNameAndType) { OptionalCopyBaseNameAndType::destroy(this) }
}

impl rt::Destroy for OptionalCopyBaseParseResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseParseResult) { OptionalCopyBaseParseResult::destroy(this) }
}

impl rt::Destroy for OptionalCopyBaseSourceFileMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseSourceFileMap) { OptionalCopyBaseSourceFileMap::destroy(this) }
}

impl rt::Destroy for OptionalCopyBaseGenericType {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseGenericType) { OptionalCopyBaseGenericType::destroy(this) }
}

impl rt::Destroy for OptionalCopyBaseTypePtrStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseTypePtrStack) { OptionalCopyBaseTypePtrStack::destroy(this) }
}

impl rt::Destroy for OptionalCopyBaseStringStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseStringStack) {
        OptionalCopyBaseStringStack::destroy_string_stack(this)
    }
}

impl rt::Destroy for OptionalCopyBaseDefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseDefinitionLocation) {
        OptionalCopyBaseDefinitionLocation::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyBaseTorqueMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseTorqueMessage) { OptionalCopyBaseTorqueMessage::destroy(this) }
}

impl rt::Destroy for OptionalCopyBaseVisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseVisitResult) { OptionalCopyBaseVisitResult::destroy(this) }
}

impl rt::Destroy for OptionalCopyBaseIncludeGuardScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseIncludeGuardScope) {
        let _hidden = rt::hide_thrown();
        OptionalCopyBaseIncludeGuardScope::destroy(this)
    }
}

impl OptionalMoveBaseSpecializationDeclaration {
    #[inline]
    pub unsafe fn with_in_place_t_and_specialization_declaration(
        p1: in_place_t,
        p2: *mut SpecializationDeclaration,
    ) -> Self {
        Self {
            base:
                __optional_copy_base::<*const SpecializationDeclaration>::with_in_place_t_and_specialization_declaration(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseStorageCategory {
    #[inline]
    pub unsafe fn new_storage_category() -> Self {
        Self { base: __optional_copy_base::<StorageCategory>::new_storage_category(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseBuiltinKind {
    #[inline]
    pub unsafe fn new_builtin_kind() -> Self {
        Self { base: __optional_copy_base::<BuiltinKind>::new_builtin_kind(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseObjectSlotKind {
    #[inline]
    pub unsafe fn new_object_slot_kind() -> Self {
        Self { base: __optional_copy_base::<ObjectSlotKind>::new_object_slot_kind(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseStringStack {
    #[inline]
    pub unsafe fn destroy_string_stack(this: *mut Self) {
        OptionalCopyBaseStringStack::destroy_string_stack(this as *mut OptionalCopyBaseStringStack);
    }
}

impl OptionalMoveBaseFnFunction_19 {
    #[inline]
    pub unsafe fn construct_copy_fn(this: *mut Self, p1: *const Self) {
        OptionalCopyBaseFnFunction_19::construct_copy_fn(
            this as *mut OptionalCopyBaseFnFunction_19,
            p1 as *const OptionalCopyBaseFnFunction_19,
        );
    }
}

impl OptionalMoveBaseLocationReference {
    #[inline]
    pub unsafe fn construct_copy_location_reference(this: *mut Self, p1: *const Self) {
        OptionalCopyBaseLocationReference::construct_copy_location_reference(
            this as *mut OptionalCopyBaseLocationReference,
            p1 as *const OptionalCopyBaseLocationReference,
        );
    }

    #[inline]
    pub unsafe fn construct_move_location_reference(this: *mut Self, __opt: *mut Self) {
        OptionalCopyBaseLocationReference::construct(this as *mut OptionalCopyBaseLocationReference);
        OptionalStorageBaseLocationReference::__construct_from(
            this as *mut OptionalStorageBaseLocationReference,
            __opt,
        );
    }
}

impl rt::Destroy for OptionalMoveBaseFnFunction_19 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseFnFunction_19) { OptionalMoveBaseFnFunction_19::destroy(this) }
}

impl rt::Destroy for OptionalMoveBaseUsizeTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseUsizeTuple) { OptionalMoveBaseUsizeTuple::destroy_3(this) }
}

impl rt::Destroy for OptionalMoveBaseTypePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseTypePtrVector) { OptionalMoveBaseTypePtrVector::destroy_7(this) }
}

impl rt::Destroy for OptionalMoveBaseTypeConstraint {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseTypeConstraint) { OptionalMoveBaseTypeConstraint::destroy_7(this) }
}

impl rt::Destroy for OptionalMoveBaseTypeExpressionPtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseTypeExpressionPtrVector) {
        OptionalMoveBaseTypeExpressionPtrVector::destroy_7(this)
    }
}

impl rt::Destroy for OptionalMoveBaseAnnotationParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseAnnotationParameter) {
        OptionalMoveBaseAnnotationParameter::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveBaseLocalLabelBinding {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseLocalLabelBinding) {
        let _hidden = rt::hide_thrown();
        OptionalMoveBaseLocalLabelBinding::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveBaseBitField {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseBitField) { OptionalMoveBaseBitField::destroy(this) }
}

impl rt::Destroy for OptionalMoveBaseCfgAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseCfgAssembler) { OptionalMoveBaseCfgAssembler::destroy(this) }
}

impl rt::Destroy for OptionalMoveBaseImplicitParameters {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseImplicitParameters) {
        OptionalMoveBaseImplicitParameters::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveBaseLocationReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseLocationReference) { OptionalMoveBaseLocationReference::destroy(this) }
}

impl rt::Destroy for OptionalMoveBaseNameAndType {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseNameAndType) { OptionalMoveBaseNameAndType::destroy(this) }
}

impl rt::Destroy for OptionalMoveBaseParseResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseParseResult) { OptionalMoveBaseParseResult::destroy(this) }
}

impl rt::Destroy for OptionalMoveBaseSourceFileMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseSourceFileMap) { OptionalMoveBaseSourceFileMap::destroy(this) }
}

impl rt::Destroy for OptionalMoveBaseGenericTypeSpecializationKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseGenericTypeSpecializationKey) {
        OptionalMoveBaseGenericTypeSpecializationKey::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveBaseTypePtrStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseTypePtrStack) { OptionalMoveBaseTypePtrStack::destroy(this) }
}

impl rt::Destroy for OptionalMoveBaseStringStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseStringStack) {
        OptionalMoveBaseStringStack::destroy_string_stack(this)
    }
}

impl rt::Destroy for OptionalMoveBaseDefinitionLocationStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseDefinitionLocationStack) {
        OptionalMoveBaseDefinitionLocationStack::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveBaseTorqueMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseTorqueMessage) { OptionalMoveBaseTorqueMessage::destroy(this) }
}

impl rt::Destroy for OptionalMoveBaseVisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseVisitResult) { OptionalMoveBaseVisitResult::destroy(this) }
}

impl rt::Destroy for OptionalMoveBaseIncludeGuardScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseIncludeGuardScope) {
        let _hidden = rt::hide_thrown();
        OptionalMoveBaseIncludeGuardScope::destroy(this)
    }
}

impl __optional_copy_assign_base<*const SpecializationDeclaration> {
    #[inline]
    pub unsafe fn with_in_place_t_and_specialization_declaration(
        p1: in_place_t,
        p2: *mut SpecializationDeclaration,
    ) -> Self {
        Self { base: OptionalMoveBaseSpecializationDeclaration::with_in_place_t_and_specialization_declaration(p1, p2) }
    }
}

impl __optional_copy_assign_base<StorageCategory> {
    #[inline]
    pub unsafe fn new_storage_category() -> Self {
        Self { base: OptionalMoveBaseStorageCategory::new_storage_category() }
    }
}

impl __optional_copy_assign_base<BuiltinKind> {
    #[inline]
    pub unsafe fn new_builtin_kind() -> Self { Self { base: OptionalMoveBaseBuiltinKind::new_builtin_kind() } }
}

impl __optional_copy_assign_base<ObjectSlotKind> {
    #[inline]
    pub unsafe fn new_object_slot_kind() -> Self {
        Self { base: OptionalMoveBaseObjectSlotKind::new_object_slot_kind() }
    }
}

impl OptionalCopyAssignBaseStringStack {
    #[inline]
    pub unsafe fn destroy_string_stack(this: *mut Self) {
        OptionalMoveBaseStringStack::destroy_string_stack(this as *mut OptionalMoveBaseStringStack);
    }
}

impl OptionalCopyAssignBaseFn_19 {
    #[inline]
    pub unsafe fn construct_copy_fn(this: *mut Self, p1: *const Self) {
        OptionalMoveBaseFnFunction_19::construct_copy_fn(
            this as *mut OptionalMoveBaseFnFunction_19,
            p1 as *const OptionalMoveBaseFnFunction_19,
        );
    }
}

impl OptionalCopyAssignBaseFalse<LocationReference, OptionalMoveBaseLocationReference> {
    #[inline]
    pub unsafe fn construct_copy_location_reference(this: *mut Self, p1: *const Self) {
        OptionalMoveBaseLocationReference::construct_copy_location_reference(
            this as *mut OptionalMoveBaseLocationReference,
            p1 as *const OptionalMoveBaseLocationReference,
        );
    }

    #[inline]
    pub unsafe fn construct_move_location_reference(this: *mut Self, p1: *mut Self) {
        OptionalMoveBaseLocationReference::construct_move_location_reference(
            this as *mut OptionalMoveBaseLocationReference,
            p1 as *mut OptionalMoveBaseLocationReference,
        );
    }
}

impl OptionalCopyAssignBaseI32Pair {
    #[inline]
    pub unsafe fn assign_i32(this: *mut Self, __opt: *const Self) -> *mut Self {
        OptionalStorageBaseI32Pair::__assign_from_i32(&raw mut (*this).base.base.base, __opt);
        this
    }
}

impl OptionalCopyAssignBaseStringBasicString {
    #[inline]
    pub unsafe fn assign_string(this: *mut Self, __opt: *const Self) -> *mut Self {
        OptionalStorageBaseStringBasicString::__assign_from_string___optional_copy_assign_base(
            &raw mut (*this).base.base.base,
            __opt,
        );
        this
    }
}

impl rt::Destroy for OptionalCopyAssignBaseFn_19 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseFn_19) { OptionalCopyAssignBaseFn_19::destroy(this) }
}

impl rt::Destroy for OptionalCopyAssignBaseFalse<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseFalse<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple>) {
        OptionalCopyAssignBaseFalse::<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple>::destroy_3(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseFalse<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseFalse<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector>) {
        OptionalCopyAssignBaseFalse::<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector>::destroy_7(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseFalse<VectorTypeConstraint, OptionalMoveBaseTypeConstraint> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseFalse<VectorTypeConstraint, OptionalMoveBaseTypeConstraint>) {
        OptionalCopyAssignBaseFalse::<VectorTypeConstraint, OptionalMoveBaseTypeConstraint>::destroy_7(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseFalse<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut OptionalCopyAssignBaseFalse<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>,
    ) {
        OptionalCopyAssignBaseFalse::<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>::destroy_7(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseFalse<AnnotationParameter, OptionalMoveBaseAnnotationParameter> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut OptionalCopyAssignBaseFalse<AnnotationParameter, OptionalMoveBaseAnnotationParameter>,
    ) {
        OptionalCopyAssignBaseFalse::<AnnotationParameter, OptionalMoveBaseAnnotationParameter>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseLocalLabel) {
        let _hidden = rt::hide_thrown();
        OptionalCopyAssignBaseLocalLabel::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseFalse<BitField, OptionalMoveBaseBitField> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseFalse<BitField, OptionalMoveBaseBitField>) {
        OptionalCopyAssignBaseFalse::<BitField, OptionalMoveBaseBitField>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseFalse<CfgAssembler, OptionalMoveBaseCfgAssembler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseFalse<CfgAssembler, OptionalMoveBaseCfgAssembler>) {
        OptionalCopyAssignBaseFalse::<CfgAssembler, OptionalMoveBaseCfgAssembler>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseFalse<ImplicitParameters, OptionalMoveBaseImplicitParameters> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseFalse<ImplicitParameters, OptionalMoveBaseImplicitParameters>) {
        OptionalCopyAssignBaseFalse::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseFalse<LocationReference, OptionalMoveBaseLocationReference> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseFalse<LocationReference, OptionalMoveBaseLocationReference>) {
        OptionalCopyAssignBaseFalse::<LocationReference, OptionalMoveBaseLocationReference>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseFalse<NameAndType, OptionalMoveBaseNameAndType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseFalse<NameAndType, OptionalMoveBaseNameAndType>) {
        OptionalCopyAssignBaseFalse::<NameAndType, OptionalMoveBaseNameAndType>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseFalse<ParseResult, OptionalMoveBaseParseResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseFalse<ParseResult, OptionalMoveBaseParseResult>) {
        OptionalCopyAssignBaseFalse::<ParseResult, OptionalMoveBaseParseResult>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseFalse<SourceFileMap, OptionalMoveBaseSourceFileMap> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseFalse<SourceFileMap, OptionalMoveBaseSourceFileMap>) {
        OptionalCopyAssignBaseFalse::<SourceFileMap, OptionalMoveBaseSourceFileMap>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseGenericType {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseGenericType) { OptionalCopyAssignBaseGenericType::destroy(this) }
}

impl rt::Destroy for OptionalCopyAssignBaseTypePtrStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseTypePtrStack) {
        OptionalCopyAssignBaseTypePtrStack::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseStringStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseStringStack) {
        OptionalCopyAssignBaseStringStack::destroy_string_stack(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseDefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseDefinitionLocation) {
        OptionalCopyAssignBaseDefinitionLocation::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseFalse<TorqueMessage, OptionalMoveBaseTorqueMessage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseFalse<TorqueMessage, OptionalMoveBaseTorqueMessage>) {
        OptionalCopyAssignBaseFalse::<TorqueMessage, OptionalMoveBaseTorqueMessage>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseFalse<VisitResult, OptionalMoveBaseVisitResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseFalse<VisitResult, OptionalMoveBaseVisitResult>) {
        OptionalCopyAssignBaseFalse::<VisitResult, OptionalMoveBaseVisitResult>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseFalse<IncludeGuardScope, OptionalMoveBaseIncludeGuardScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseFalse<IncludeGuardScope, OptionalMoveBaseIncludeGuardScope>) {
        let _hidden = rt::hide_thrown();
        OptionalCopyAssignBaseFalse::<IncludeGuardScope, OptionalMoveBaseIncludeGuardScope>::destroy(this)
    }
}

impl __optional_move_assign_base<*const SpecializationDeclaration> {
    #[inline]
    pub unsafe fn with_in_place_t_and_specialization_declaration(
        p1: in_place_t,
        p2: *mut SpecializationDeclaration,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<*const SpecializationDeclaration>::with_in_place_t_and_specialization_declaration(p1, p2) }
    }
}

impl __optional_move_assign_base<StorageCategory> {
    #[inline]
    pub unsafe fn new_storage_category() -> Self {
        Self { base: __optional_copy_assign_base::<StorageCategory>::new_storage_category() }
    }
}

impl __optional_move_assign_base<BuiltinKind> {
    #[inline]
    pub unsafe fn new_builtin_kind() -> Self {
        Self { base: __optional_copy_assign_base::<BuiltinKind>::new_builtin_kind() }
    }
}

impl __optional_move_assign_base<ObjectSlotKind> {
    #[inline]
    pub unsafe fn new_object_slot_kind() -> Self {
        Self { base: __optional_copy_assign_base::<ObjectSlotKind>::new_object_slot_kind() }
    }
}

impl OptionalMoveAssignBaseStringStack {
    #[inline]
    pub unsafe fn destroy_string_stack(this: *mut Self) {
        OptionalCopyAssignBaseStringStack::destroy_string_stack(this as *mut OptionalCopyAssignBaseStringStack);
    }

    #[inline]
    pub unsafe fn assign_move_string_stack(this: *mut Self, __opt: *mut Self) -> *mut Self {
        OptionalStorageBaseStringStack::__assign_from_string_stack_optional_move_assign_base(
            &raw mut (*this).base.base.base.base,
            __opt,
        );
        this
    }
}

impl OptionalMoveAssignBaseFn_19 {
    #[inline]
    pub unsafe fn construct_copy_fn(this: *mut Self, __opt: *const Self) {
        OptionalCopyAssignBaseFn_19::construct_copy_fn(
            this as *mut OptionalCopyAssignBaseFn_19,
            __opt as *const OptionalCopyAssignBaseFn_19,
        );
    }
}

impl OptionalMoveAssignBaseFalse<LocationReference, OptionalMoveBaseLocationReference> {
    #[inline]
    pub unsafe fn construct_copy_location_reference(this: *mut Self, __opt: *const Self) {
        OptionalCopyAssignBaseFalse::<LocationReference, OptionalMoveBaseLocationReference>::construct_copy_location_reference(this as *mut OptionalCopyAssignBaseFalse<LocationReference, OptionalMoveBaseLocationReference>, __opt as *const OptionalCopyAssignBaseFalse<LocationReference, OptionalMoveBaseLocationReference>);
    }

    #[inline]
    pub unsafe fn construct_move_location_reference(this: *mut Self, p1: *mut Self) {
        OptionalCopyAssignBaseFalse::<LocationReference, OptionalMoveBaseLocationReference>::construct_move_location_reference(this as *mut OptionalCopyAssignBaseFalse<LocationReference, OptionalMoveBaseLocationReference>, p1 as *mut OptionalCopyAssignBaseFalse<LocationReference, OptionalMoveBaseLocationReference>);
    }
}

impl OptionalMoveAssignBaseStringBasicString {
    #[inline]
    pub unsafe fn assign_string(this: *mut Self, p1: *const Self) -> *mut Self {
        OptionalCopyAssignBaseStringBasicString::assign_string(
            this as *mut OptionalCopyAssignBaseStringBasicString,
            p1 as *const OptionalCopyAssignBaseStringBasicString,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_move_string_basic_string(this: *mut Self, __opt: *mut Self) -> *mut Self {
        OptionalStorageBaseStringBasicString::__assign_from_optional_move_assign_base(
            &raw mut (*this).base.base.base.base,
            __opt,
        );
        this
    }
}

impl OptionalMoveAssignBaseFalse<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector> {
    #[inline]
    pub unsafe fn assign_move_type(this: *mut Self, __opt: *mut Self) -> *mut Self {
        OptionalStorageBaseTypePtrVector::__assign_from_type(&raw mut (*this).base.base.base.base, __opt);
        this
    }
}

impl rt::Destroy for OptionalMoveAssignBaseFn_19 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseFn_19) { OptionalMoveAssignBaseFn_19::destroy(this) }
}

impl rt::Destroy for OptionalMoveAssignBaseStringBasicString {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseStringBasicString) {
        OptionalMoveAssignBaseStringBasicString::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseFalse<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseFalse<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple>) {
        OptionalMoveAssignBaseFalse::<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple>::destroy_3(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseFalse<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseFalse<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector>) {
        OptionalMoveAssignBaseFalse::<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector>::destroy_7(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseFalse<VectorTypeConstraint, OptionalMoveBaseTypeConstraint> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseFalse<VectorTypeConstraint, OptionalMoveBaseTypeConstraint>) {
        OptionalMoveAssignBaseFalse::<VectorTypeConstraint, OptionalMoveBaseTypeConstraint>::destroy_7(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseFalse<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut OptionalMoveAssignBaseFalse<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>,
    ) {
        OptionalMoveAssignBaseFalse::<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>::destroy_7(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseFalse<AnnotationParameter, OptionalMoveBaseAnnotationParameter> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut OptionalMoveAssignBaseFalse<AnnotationParameter, OptionalMoveBaseAnnotationParameter>,
    ) {
        OptionalMoveAssignBaseFalse::<AnnotationParameter, OptionalMoveBaseAnnotationParameter>::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseLocalLabel) {
        let _hidden = rt::hide_thrown();
        OptionalMoveAssignBaseLocalLabel::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseFalse<BitField, OptionalMoveBaseBitField> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseFalse<BitField, OptionalMoveBaseBitField>) {
        OptionalMoveAssignBaseFalse::<BitField, OptionalMoveBaseBitField>::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseFalse<CfgAssembler, OptionalMoveBaseCfgAssembler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseFalse<CfgAssembler, OptionalMoveBaseCfgAssembler>) {
        OptionalMoveAssignBaseFalse::<CfgAssembler, OptionalMoveBaseCfgAssembler>::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseFalse<ImplicitParameters, OptionalMoveBaseImplicitParameters> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseFalse<ImplicitParameters, OptionalMoveBaseImplicitParameters>) {
        OptionalMoveAssignBaseFalse::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseFalse<LocationReference, OptionalMoveBaseLocationReference> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseFalse<LocationReference, OptionalMoveBaseLocationReference>) {
        OptionalMoveAssignBaseFalse::<LocationReference, OptionalMoveBaseLocationReference>::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseFalse<NameAndType, OptionalMoveBaseNameAndType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseFalse<NameAndType, OptionalMoveBaseNameAndType>) {
        OptionalMoveAssignBaseFalse::<NameAndType, OptionalMoveBaseNameAndType>::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseFalse<ParseResult, OptionalMoveBaseParseResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseFalse<ParseResult, OptionalMoveBaseParseResult>) {
        OptionalMoveAssignBaseFalse::<ParseResult, OptionalMoveBaseParseResult>::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseFalse<SourceFileMap, OptionalMoveBaseSourceFileMap> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseFalse<SourceFileMap, OptionalMoveBaseSourceFileMap>) {
        OptionalMoveAssignBaseFalse::<SourceFileMap, OptionalMoveBaseSourceFileMap>::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseGenericType {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseGenericType) { OptionalMoveAssignBaseGenericType::destroy(this) }
}

impl rt::Destroy for OptionalMoveAssignBaseTypePtrStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseTypePtrStack) {
        OptionalMoveAssignBaseTypePtrStack::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseStringStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseStringStack) {
        OptionalMoveAssignBaseStringStack::destroy_string_stack(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseDefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseDefinitionLocation) {
        OptionalMoveAssignBaseDefinitionLocation::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseFalse<TorqueMessage, OptionalMoveBaseTorqueMessage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseFalse<TorqueMessage, OptionalMoveBaseTorqueMessage>) {
        OptionalMoveAssignBaseFalse::<TorqueMessage, OptionalMoveBaseTorqueMessage>::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseFalse<VisitResult, OptionalMoveBaseVisitResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseFalse<VisitResult, OptionalMoveBaseVisitResult>) {
        OptionalMoveAssignBaseFalse::<VisitResult, OptionalMoveBaseVisitResult>::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseFalse<IncludeGuardScope, OptionalMoveBaseIncludeGuardScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseFalse<IncludeGuardScope, OptionalMoveBaseIncludeGuardScope>) {
        let _hidden = rt::hide_thrown();
        OptionalMoveAssignBaseFalse::<IncludeGuardScope, OptionalMoveBaseIncludeGuardScope>::destroy(this)
    }
}

impl OptionalStringStack {
    #[inline]
    pub unsafe fn destroy_string_stack(this: *mut Self) {
        OptionalMoveAssignBaseStringStack::destroy_string_stack(this as *mut OptionalMoveAssignBaseStringStack);
    }

    #[inline]
    pub unsafe fn assign_move_string_stack(this: *mut Self, p1: *mut Self) -> *mut Self {
        OptionalMoveAssignBaseStringStack::assign_move_string_stack(
            this as *mut OptionalMoveAssignBaseStringStack,
            p1 as *mut OptionalMoveAssignBaseStringStack,
        );
        this
    }
}

impl OptionalFn_19 {
    #[inline]
    pub unsafe fn construct_copy_fn(this: *mut Self, p1: *const Self) {
        OptionalMoveAssignBaseFn_19::construct_copy_fn(
            this as *mut OptionalMoveAssignBaseFn_19,
            p1 as *const OptionalMoveAssignBaseFn_19,
        );
    }
}

impl optional_2<LocationReference, OptionalMoveBaseLocationReference> {
    #[inline]
    pub unsafe fn construct_copy_location_reference(this: *mut Self, p1: *const Self) {
        OptionalMoveAssignBaseFalse::<LocationReference, OptionalMoveBaseLocationReference>::construct_copy_location_reference(this as *mut OptionalMoveAssignBaseFalse<LocationReference, OptionalMoveBaseLocationReference>, p1 as *const OptionalMoveAssignBaseFalse<LocationReference, OptionalMoveBaseLocationReference>);
    }

    #[inline]
    pub unsafe fn construct_move_location_reference(this: *mut Self, p1: *mut Self) {
        OptionalMoveAssignBaseFalse::<LocationReference, OptionalMoveBaseLocationReference>::construct_move_location_reference(this as *mut OptionalMoveAssignBaseFalse<LocationReference, OptionalMoveBaseLocationReference>, p1 as *mut OptionalMoveAssignBaseFalse<LocationReference, OptionalMoveBaseLocationReference>);
    }
}

impl optional<StorageCategory> {
    #[inline]
    pub unsafe fn from_nullopt_t_storage_category(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<StorageCategory>::new_storage_category() }
    }
}

impl optional<BuiltinKind> {
    #[inline]
    pub unsafe fn from_nullopt_t_builtin_kind(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<BuiltinKind>::new_builtin_kind() }
    }
}

impl optional<ObjectSlotKind> {
    #[inline]
    pub unsafe fn from_nullopt_t_object_slot_kind(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<ObjectSlotKind>::new_object_slot_kind() }
    }
}

impl optional<*const SpecializationDeclaration> {
    #[inline]
    pub unsafe fn from_v_specialization_declaration(__v: *mut SpecializationDeclaration) -> Self {
        Self { base: __optional_move_assign_base::<*const SpecializationDeclaration>::with_in_place_t_and_specialization_declaration(IN_PLACE, __v) }
    }
}

impl OptionalStringBasicString {
    #[inline]
    pub unsafe fn construct_from_v_string(this: *mut Self, __v: *const basic_string<i8>) {
        OptionalMoveAssignBaseStringBasicString::construct_with_in_place_t::<
            *const basic_string<i8>,
            basic_string<i8>,
            0,
        >(this as *mut OptionalMoveAssignBaseStringBasicString, IN_PLACE, __v);
    }

    #[inline]
    pub unsafe fn assign_optional_string(this: *mut Self, p1: *const Self) -> *mut Self {
        OptionalMoveAssignBaseStringBasicString::assign_string(
            this as *mut OptionalMoveAssignBaseStringBasicString,
            p1 as *const OptionalMoveAssignBaseStringBasicString,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_move_string_basic_string(this: *mut Self, p1: *mut Self) -> *mut Self {
        OptionalMoveAssignBaseStringBasicString::assign_move_string_basic_string(
            this as *mut OptionalMoveAssignBaseStringBasicString,
            p1 as *mut OptionalMoveAssignBaseStringBasicString,
        );
        this
    }

    #[inline]
    pub unsafe fn value_mut_string(this: *mut Self) -> *mut basic_string<i8> {
        if !OptionalStorageBaseStringBasicString::has_value_2(&raw const (*this).base.base.base.base.base) {
            __throw_bad_optional_access();
        }
        OptionalStorageBaseStringBasicString::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional<*const Callable> {
    /// LWG2756: conditionally explicit conversion from optional<_Up>&&
    #[inline]
    pub unsafe fn construct_from_optional_move(this: *mut Self, __v: *mut optional<*mut Callable>) {
        let made = __optional_move_assign_base::<*const Callable>::new_3();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(__optional_move_assign_base<*const Callable>, base.base.base.base.base.__engaged)
                + size_of::<bool>(),
        );
        OptionalStorageBaseCallable::__construct_from_callable(&raw mut (*this).base.base.base.base.base, __v);
    }
}

impl optional_2<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector> {
    #[inline]
    pub unsafe fn assign_move_type(this: *mut Self, p1: *mut Self) -> *mut Self {
        OptionalMoveAssignBaseFalse::<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector>::assign_move_type(
            this as *mut OptionalMoveAssignBaseFalse<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector>,
            p1 as *mut OptionalMoveAssignBaseFalse<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector>,
        );
        this
    }

    /// LWG2756
    #[inline]
    pub unsafe fn assign_v_type(this: *mut Self, __v: *mut VectorTypePtrAllocator) -> *mut Self {
        if OptionalStorageBaseTypePtrVector::has_value_2(&raw const (*this).base.base.base.base.base) {
            VectorTypePtrAllocator::assign_x_vector(
                OptionalStorageBaseTypePtrVector::__get(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            OptionalStorageBaseTypePtrVector::__construct_ref(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

impl optional<ClassFieldIndexInfo> {
    #[inline]
    pub unsafe fn assign_v_class_field_index_info(this: *mut Self, __v: ClassFieldIndexInfo) -> *mut Self {
        if OptionalStorageBaseClassFieldIndexInfo::has_value_3(&raw const (*this).base.base.base.base.base) {
            *OptionalStorageBaseClassFieldIndexInfo::__get_2(&raw mut (*this).base.base.base.base.base) = __v;
        } else {
            OptionalStorageBaseClassFieldIndexInfo::__construct_11(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

impl optional<SourcePosition> {
    #[inline]
    pub unsafe fn assign_v_source_position(this: *mut Self, __v: *mut SourcePosition) -> *mut Self {
        if OptionalStorageBaseSourcePosition::has_value_3(&raw const (*this).base.base.base.base.base) {
            *OptionalStorageBaseSourcePosition::__get_2(&raw mut (*this).base.base.base.base.base) = *__v;
        } else {
            OptionalStorageBaseSourcePosition::__construct_source_position(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl OptionalLocalLabel {
    #[inline]
    pub unsafe fn emplace_local_label(
        this: *mut Self,
        __args: *mut *mut BindingsManager<LocalLabel>,
        __args_2: *const *const i8,
        __args_3: *mut LocalLabel,
    ) -> *mut Binding<LocalLabel> {
        __optional_destruct_base::<Binding<LocalLabel>>::reset(
            this as *mut __optional_destruct_base<Binding<LocalLabel>>,
        );
        OptionalStorageBaseLocalLabelBinding::__construct_local_label(
            this as *mut OptionalStorageBaseLocalLabelBinding,
            *__args,
            *__args_2,
            __args_3,
        );
        OptionalStorageBaseLocalLabelBinding::__get(this as *mut OptionalStorageBaseLocalLabelBinding)
    }
}

impl optional_2<IncludeGuardScope, OptionalMoveBaseIncludeGuardScope> {
    #[inline]
    pub unsafe fn emplace_file(
        this: *mut Self,
        __args: *mut *mut File,
        __args_2: *mut basic_string<i8>,
    ) -> *mut IncludeGuardScope {
        __optional_destruct_base::<IncludeGuardScope>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseIncludeGuardScope::__construct_file(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            __args_2,
        );
        OptionalStorageBaseIncludeGuardScope::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl OptionalGenericType {
    #[inline]
    pub unsafe fn value_generic_type(this: *const Self) -> *const SpecializationKey<GenericType> {
        if !OptionalStorageBaseGenericTypeSpecializationKey::has_value_2(&raw const (*this).base.base.base.base.base) {
            __throw_bad_optional_access();
        }
        OptionalStorageBaseGenericTypeSpecializationKey::__get_const_2(&raw const (*this).base.base.base.base.base)
    }
}

impl optional<*const Type> {
    #[inline]
    pub unsafe fn value_or_type(this: *const Self, __v: *mut *mut rt::c_void) -> *const Type {
        if (*this).base.base.base.base.base.has_value() {
            *OptionalStorageBaseTypePtr::__get_const(&raw const (*this).base.base.base.base.base)
        } else {
            std::ptr::null::<Type>()
        }
    }
}

impl optional<*const AggregateType> {
    #[inline]
    pub unsafe fn value_or_mut_aggregate_type(this: *mut Self, __v: *mut *mut rt::c_void) -> *const AggregateType {
        if (*this).base.base.base.base.base.has_value() {
            *OptionalStorageBaseAggregateType::__get_2(&raw mut (*this).base.base.base.base.base)
        } else {
            std::ptr::null::<AggregateType>()
        }
    }
}

impl rt::Destroy for OptionalFn_19 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalFn_19) { OptionalFn_19::destroy(this) }
}

impl rt::Destroy for optional_2<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple>) {
        optional_2::<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple>::destroy_3(this)
    }
}

impl rt::Destroy for optional_2<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector>) {
        optional_2::<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector>::destroy_7(this)
    }
}

impl rt::Destroy for optional_2<VectorTypeConstraint, OptionalMoveBaseTypeConstraint> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<VectorTypeConstraint, OptionalMoveBaseTypeConstraint>) {
        optional_2::<VectorTypeConstraint, OptionalMoveBaseTypeConstraint>::destroy_7(this)
    }
}

impl rt::Destroy for optional_2<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>) {
        optional_2::<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>::destroy_7(this)
    }
}

impl rt::Destroy for optional_2<AnnotationParameter, OptionalMoveBaseAnnotationParameter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<AnnotationParameter, OptionalMoveBaseAnnotationParameter>) {
        optional_2::<AnnotationParameter, OptionalMoveBaseAnnotationParameter>::destroy(this)
    }
}

impl rt::Destroy for OptionalLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalLocalLabel) {
        let _hidden = rt::hide_thrown();
        OptionalLocalLabel::destroy(this)
    }
}

impl rt::Destroy for optional_2<BitField, OptionalMoveBaseBitField> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<BitField, OptionalMoveBaseBitField>) {
        optional_2::<BitField, OptionalMoveBaseBitField>::destroy(this)
    }
}

impl rt::Destroy for optional_2<CfgAssembler, OptionalMoveBaseCfgAssembler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<CfgAssembler, OptionalMoveBaseCfgAssembler>) {
        optional_2::<CfgAssembler, OptionalMoveBaseCfgAssembler>::destroy(this)
    }
}

impl rt::Destroy for optional_2<ImplicitParameters, OptionalMoveBaseImplicitParameters> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ImplicitParameters, OptionalMoveBaseImplicitParameters>) {
        optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::destroy(this)
    }
}

impl rt::Destroy for optional_2<LocationReference, OptionalMoveBaseLocationReference> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<LocationReference, OptionalMoveBaseLocationReference>) {
        optional_2::<LocationReference, OptionalMoveBaseLocationReference>::destroy(this)
    }
}

impl rt::Destroy for optional_2<ParseResult, OptionalMoveBaseParseResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>) {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::destroy(this)
    }
}

impl rt::Destroy for optional_2<SourceFileMap, OptionalMoveBaseSourceFileMap> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<SourceFileMap, OptionalMoveBaseSourceFileMap>) {
        optional_2::<SourceFileMap, OptionalMoveBaseSourceFileMap>::destroy(this)
    }
}

impl rt::Destroy for OptionalGenericType {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalGenericType) { OptionalGenericType::destroy(this) }
}

impl rt::Destroy for OptionalTypePtrStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTypePtrStack) { OptionalTypePtrStack::destroy(this) }
}

impl rt::Destroy for OptionalStringStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStringStack) { OptionalStringStack::destroy_string_stack(this) }
}

impl rt::Destroy for OptionalDefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalDefinitionLocation) { OptionalDefinitionLocation::destroy(this) }
}

impl rt::Destroy for optional_2<TorqueMessage, OptionalMoveBaseTorqueMessage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<TorqueMessage, OptionalMoveBaseTorqueMessage>) {
        optional_2::<TorqueMessage, OptionalMoveBaseTorqueMessage>::destroy(this)
    }
}

impl rt::Destroy for optional_2<VisitResult, OptionalMoveBaseVisitResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<VisitResult, OptionalMoveBaseVisitResult>) {
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::destroy(this)
    }
}

impl rt::Destroy for optional_2<IncludeGuardScope, OptionalMoveBaseIncludeGuardScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<IncludeGuardScope, OptionalMoveBaseIncludeGuardScope>) {
        let _hidden = rt::hide_thrown();
        optional_2::<IncludeGuardScope, OptionalMoveBaseIncludeGuardScope>::destroy(this)
    }
}
