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
use crate::lib::memory::{__construct_at_2, __construct_at_ptr_11, __construct_at_ptr_ptr_4, allocator};
use crate::lib::optional::{
    MaybeSpecializationKey, OptionalAnnotationParameter, OptionalBitField, OptionalCfgAssembler,
    OptionalCopyAssignBaseAnnotationParameter, OptionalCopyAssignBaseBitField, OptionalCopyAssignBaseCfgAssembler,
    OptionalCopyAssignBaseImplicitParameters, OptionalCopyAssignBaseIncludeGuardScope,
    OptionalCopyAssignBaseLocationReference, OptionalCopyAssignBaseNameAndType, OptionalCopyAssignBaseParseResult,
    OptionalCopyAssignBaseSourceFileMap, OptionalCopyAssignBaseStringBasicString, OptionalCopyAssignBaseTorqueMessage,
    OptionalCopyAssignBaseTrue, OptionalCopyAssignBaseTypeConstraint, OptionalCopyAssignBaseTypeExpression,
    OptionalCopyAssignBaseTypeVector, OptionalCopyAssignBaseUsizeTuple, OptionalCopyAssignBaseVisitResult,
    OptionalCopyBaseDefinitionLocation, OptionalCopyBaseFalse, OptionalCopyBaseFnFunction_19,
    OptionalCopyBaseGenericType, OptionalCopyBaseLocalLabel, OptionalCopyBaseStringStack, OptionalCopyBaseType,
    OptionalCopyBaseTypeConstraint, OptionalCopyBaseTypeExpression, OptionalDestructBaseTrue,
    OptionalImplicitParameters, OptionalIncludeGuardScope, OptionalLocationReference,
    OptionalMoveAssignBaseAnnotationParameter, OptionalMoveAssignBaseBitField, OptionalMoveAssignBaseCfgAssembler,
    OptionalMoveAssignBaseImplicitParameters, OptionalMoveAssignBaseIncludeGuardScope,
    OptionalMoveAssignBaseLocationReference, OptionalMoveAssignBaseNameAndType, OptionalMoveAssignBaseParseResult,
    OptionalMoveAssignBaseSourceFileMap, OptionalMoveAssignBaseStringBasicString, OptionalMoveAssignBaseTorqueMessage,
    OptionalMoveAssignBaseTrue, OptionalMoveAssignBaseTypeConstraint, OptionalMoveAssignBaseTypeExpression,
    OptionalMoveAssignBaseTypeVector, OptionalMoveAssignBaseUsizeTuple, OptionalMoveAssignBaseVisitResult,
    OptionalMoveBaseDefinitionLocation, OptionalMoveBaseFnFunction_19, OptionalMoveBaseGenericType,
    OptionalMoveBaseI32Pair, OptionalMoveBaseLocalLabel, OptionalMoveBaseStringStack, OptionalMoveBaseTrue,
    OptionalMoveBaseTypeConstraint, OptionalMoveBaseTypeExpression, OptionalMoveBaseTypePtr, OptionalParseResult,
    OptionalSourceFileMap, OptionalStorageBaseDefinitionLocation, OptionalStorageBaseFnFunction_19,
    OptionalStorageBaseGenericType, OptionalStorageBaseI32Pair, OptionalStorageBaseLocalLabel,
    OptionalStorageBaseStringStack, OptionalStorageBaseTypeConstraint, OptionalStorageBaseTypeExpression,
    OptionalStorageBaseTypePtr, OptionalStringBasicString, OptionalTorqueMessage, OptionalTypeConstraint,
    OptionalTypeExpression, OptionalTypeVector, OptionalUsizeTuple, OptionalVisitResult, __optional_copy_assign_base,
    __optional_copy_base, __optional_destruct_base, __optional_move_assign_base, __optional_move_base,
    __optional_storage_base, __throw_bad_optional_access, nullopt_t, optional, optional_2,
};
use crate::lib::string::{eq, string};
use crate::lib::utility::{IN_PLACE, in_place_t, pair};
use crate::lib::vector::{TypeVector, vector};
use crate::src::torque::ast::{
    AnnotationParameter, ClassFieldIndexInfo, ImplicitParameters, SpecializationDeclaration, TypeExpression,
};
use crate::src::torque::cfg::CfgAssembler;
use crate::src::torque::copies::lib::memory::{
    __construct_at_callable, __construct_at_type_vector_ptr, __construct_at_visit_result,
};
use crate::src::torque::copies::lib::tuple::TupleUsizeString;
use crate::src::torque::cpp_builder::{File, IncludeGuardScope};
use crate::src::torque::declarable::{BuiltinKind, Callable, GenericType, TypeConstraint};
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

impl __optional_destruct_base<Stack<string>> {
    #[inline]
    pub unsafe fn destroy_string_stack(this: *mut Self) {
        if (*this).__engaged {
            Stack::<string>::destroy_string(&raw mut (*this).__val);
        }
    }

    #[inline]
    pub unsafe fn reset_string(this: *mut Self) {
        if (*this).__engaged {
            Stack::<string>::destroy_string(&raw mut (*this).__val);
            (*this).__engaged = false;
        }
    }
}

impl __optional_destruct_base<TypeVector> {
    #[inline]
    pub unsafe fn reset_type_vector(this: *mut Self) {
        if (*this).__engaged {
            TypeVector::destroy_3(&raw mut (*this).__val);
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

impl rt::Destroy for __optional_destruct_base<TupleUsizeString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<TupleUsizeString>) {
        __optional_destruct_base::<TupleUsizeString>::destroy(this)
    }
}

impl rt::Destroy for __optional_destruct_base<TypeVector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<TypeVector>) {
        __optional_destruct_base::<TypeVector>::destroy_2(this)
    }
}

impl rt::Destroy for __optional_destruct_base<vector<TypeConstraint, allocator<TypeConstraint>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<vector<TypeConstraint, allocator<TypeConstraint>>>) {
        __optional_destruct_base::<vector<TypeConstraint, allocator<TypeConstraint>>>::destroy_2(this)
    }
}

impl rt::Destroy for __optional_destruct_base<vector<*mut TypeExpression, allocator<*mut TypeExpression>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __optional_destruct_base<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>,
    ) {
        __optional_destruct_base::<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>::destroy_2(this)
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

impl rt::Destroy for __optional_destruct_base<Stack<string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<Stack<string>>) {
        __optional_destruct_base::<Stack<string>>::destroy_string_stack(this)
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

impl
    __optional_storage_base<
        *const SpecializationDeclaration,
        OptionalDestructBaseTrue<*const SpecializationDeclaration>,
    >
{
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

impl __optional_storage_base<StorageCategory, OptionalDestructBaseTrue<StorageCategory>> {
    #[inline]
    pub unsafe fn new_storage_category() -> Self {
        Self {
            base: OptionalDestructBaseTrue::<StorageCategory>::new_storage_category(),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base<BuiltinKind, OptionalDestructBaseTrue<BuiltinKind>> {
    #[inline]
    pub unsafe fn new_builtin_kind() -> Self {
        Self { base: OptionalDestructBaseTrue::<BuiltinKind>::new_builtin_kind(), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base<ObjectSlotKind, OptionalDestructBaseTrue<ObjectSlotKind>> {
    #[inline]
    pub unsafe fn new_object_slot_kind() -> Self {
        Self { base: OptionalDestructBaseTrue::<ObjectSlotKind>::new_object_slot_kind(), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBaseStringStack {
    #[inline]
    pub unsafe fn destroy_string_stack(this: *mut Self) {
        __optional_destruct_base::<Stack<string>>::destroy_string_stack(
            this as *mut __optional_destruct_base<Stack<string>>,
        );
    }

    #[inline]
    pub unsafe fn __assign_from_string_stack(
        this: *mut Self,
        __opt: *mut __optional_move_assign_base<Stack<string>, OptionalMoveBaseStringStack>,
    ) {
        if (*this).base.__engaged == Self::has_value(__opt as *const Self) {
            if (*this).base.__engaged {
                Stack::<string>::assign_move(&raw mut (*this).base.__val, Self::__get_move(__opt as *mut Self));
            }
        } else if (*this).base.__engaged {
            __optional_destruct_base::<Stack<string>>::reset_string(
                this as *mut __optional_destruct_base<Stack<string>>,
            );
        } else {
            Self::__construct_6::<*mut Stack<string>>(this, Self::__get_move(__opt as *mut Self));
        }
    }
}

impl __optional_storage_base<*const Callable, OptionalDestructBaseTrue<*const Callable>> {
    #[inline]
    pub unsafe fn __construct_callable(this: *mut Self, __args: *mut Callable) {
        __construct_at_callable(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_from(this: *mut Self, __opt: *mut optional<*mut Callable>) {
        if (*__opt).base.base.base.base.base.has_value() {
            Self::__construct_callable(
                this,
                *__optional_storage_base::<*mut Callable, OptionalDestructBaseTrue<*mut Callable>>::__get_move(
                    __opt as *mut __optional_storage_base<*mut Callable, OptionalDestructBaseTrue<*mut Callable>>,
                ),
            );
        }
    }
}

impl __optional_storage_base<TypeVector, __optional_destruct_base<TypeVector>> {
    #[inline]
    pub unsafe fn __construct_type_vector(this: *mut Self, __args: *mut TypeVector) {
        __construct_at_type_vector_ptr(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __assign_from_type_vector(this: *mut Self, __opt: *mut OptionalMoveAssignBaseTypeVector) {
        if (*this).base.__engaged == Self::has_value(__opt as *const Self) {
            if (*this).base.__engaged {
                TypeVector::assign_move_move_2(&raw mut (*this).base.__val, Self::__get_move(__opt as *mut Self));
            }
        } else if (*this).base.__engaged {
            __optional_destruct_base::<TypeVector>::reset_type_vector(
                this as *mut __optional_destruct_base<TypeVector>,
            );
        } else {
            Self::__construct_6::<*mut TypeVector>(this, Self::__get_move(__opt as *mut Self));
        }
    }
}

impl OptionalStorageBaseLocalLabel {
    #[inline]
    pub unsafe fn __construct_str(
        this: *mut Self,
        __args: *mut BindingsManager<LocalLabel>,
        __args_2: *const i8,
        __args_3: *mut LocalLabel,
    ) {
        __construct_at_2::<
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

impl __optional_storage_base<SourcePosition, OptionalDestructBaseTrue<SourcePosition>> {
    #[inline]
    pub unsafe fn __construct_source_position(this: *mut Self, __args: *mut SourcePosition) {
        __construct_at_ptr_11::<SourcePosition>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<VisitResult, __optional_destruct_base<VisitResult>> {
    #[inline]
    pub unsafe fn __construct_visit_result(this: *mut Self, __args: *mut VisitResult) {
        __construct_at_visit_result(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __assign_from_visit_result(this: *mut Self, __opt: *mut OptionalMoveAssignBaseVisitResult) {
        if (*this).base.__engaged == Self::has_value(__opt as *const Self) {
            if (*this).base.__engaged {
                VisitResult::assign_move(&raw mut (*this).base.__val, Self::__get_move(__opt as *mut Self));
            }
        } else if (*this).base.__engaged {
            __optional_destruct_base::<VisitResult>::reset(this as *mut __optional_destruct_base<VisitResult>);
        } else {
            Self::__construct_7::<*mut VisitResult>(this, Self::__get_move(__opt as *mut Self));
        }
    }
}

impl __optional_storage_base<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>> {
    #[inline]
    pub unsafe fn __construct_string(this: *mut Self, __args: *mut File, __args_2: *mut string) {
        __construct_at_ptr_ptr_4::<IncludeGuardScope, *mut File, *mut string, *mut File, string>(
            &raw mut (*this).base.__val,
            __args,
            __args_2,
        );
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseI32Pair {
    #[inline]
    pub unsafe fn __assign_from_i32(
        this: *mut Self,
        __opt: *const __optional_copy_assign_base<pair<i32, i32>, OptionalMoveBaseI32Pair>,
    ) {
        if (*this).base.__engaged == (*__opt).base.base.base.has_value() {
            if (*this).base.__engaged {
                pair::<i32, i32>::assign(&raw mut (*this).base.__val, Self::__get(&raw const (*__opt).base.base.base));
            }
        } else if (*this).base.__engaged {
            OptionalDestructBaseTrue::<pair<i32, i32>>::reset(this as *mut OptionalDestructBaseTrue<pair<i32, i32>>);
        } else {
            Self::__construct_5(this, *Self::__get(&raw const (*__opt).base.base.base));
        }
    }
}

impl __optional_storage_base<string, __optional_destruct_base<string>> {
    #[inline]
    pub unsafe fn __assign_from_string_optional_copy_assign_base(
        this: *mut Self,
        __opt: *const OptionalCopyAssignBaseStringBasicString,
    ) {
        if (*this).base.__engaged == Self::has_value(&raw const (*__opt).base.base.base) {
            if (*this).base.__engaged {
                string::assign_str_str_2(&raw mut (*this).base.__val, Self::__get(&raw const (*__opt).base.base.base));
            }
        } else if (*this).base.__engaged {
            __optional_destruct_base::<string>::reset(this as *mut __optional_destruct_base<string>);
        } else {
            Self::__construct_6::<*const string>(this, Self::__get(&raw const (*__opt).base.base.base));
        }
    }
}

impl rt::Destroy for OptionalStorageBaseFnFunction_19 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseFnFunction_19) { OptionalStorageBaseFnFunction_19::destroy(this) }
}

impl rt::Destroy for __optional_storage_base<TupleUsizeString, __optional_destruct_base<TupleUsizeString>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __optional_storage_base<TupleUsizeString, __optional_destruct_base<TupleUsizeString>>,
    ) {
        __optional_storage_base::<TupleUsizeString, __optional_destruct_base<TupleUsizeString>>::destroy(this)
    }
}

impl rt::Destroy for __optional_storage_base<TypeVector, __optional_destruct_base<TypeVector>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base<TypeVector, __optional_destruct_base<TypeVector>>) {
        __optional_storage_base::<TypeVector, __optional_destruct_base<TypeVector>>::destroy_2(this)
    }
}

impl rt::Destroy for OptionalStorageBaseTypeConstraint {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseTypeConstraint) {
        OptionalStorageBaseTypeConstraint::destroy_2(this)
    }
}

impl rt::Destroy for OptionalStorageBaseTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseTypeExpression) {
        OptionalStorageBaseTypeExpression::destroy_2(this)
    }
}

impl rt::Destroy for __optional_storage_base<AnnotationParameter, __optional_destruct_base<AnnotationParameter>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __optional_storage_base<AnnotationParameter, __optional_destruct_base<AnnotationParameter>>,
    ) {
        __optional_storage_base::<AnnotationParameter, __optional_destruct_base<AnnotationParameter>>::destroy(this)
    }
}

impl rt::Destroy for OptionalStorageBaseLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseLocalLabel) {
        let _hidden = rt::hide_thrown();
        OptionalStorageBaseLocalLabel::destroy(this)
    }
}

impl rt::Destroy for __optional_storage_base<BitField, __optional_destruct_base<BitField>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base<BitField, __optional_destruct_base<BitField>>) {
        __optional_storage_base::<BitField, __optional_destruct_base<BitField>>::destroy(this)
    }
}

impl rt::Destroy for __optional_storage_base<CfgAssembler, __optional_destruct_base<CfgAssembler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base<CfgAssembler, __optional_destruct_base<CfgAssembler>>) {
        __optional_storage_base::<CfgAssembler, __optional_destruct_base<CfgAssembler>>::destroy(this)
    }
}

impl rt::Destroy for __optional_storage_base<ImplicitParameters, __optional_destruct_base<ImplicitParameters>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __optional_storage_base<ImplicitParameters, __optional_destruct_base<ImplicitParameters>>,
    ) {
        __optional_storage_base::<ImplicitParameters, __optional_destruct_base<ImplicitParameters>>::destroy(this)
    }
}

impl rt::Destroy for __optional_storage_base<LocationReference, __optional_destruct_base<LocationReference>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __optional_storage_base<LocationReference, __optional_destruct_base<LocationReference>>,
    ) {
        __optional_storage_base::<LocationReference, __optional_destruct_base<LocationReference>>::destroy(this)
    }
}

impl rt::Destroy for __optional_storage_base<NameAndType, __optional_destruct_base<NameAndType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base<NameAndType, __optional_destruct_base<NameAndType>>) {
        __optional_storage_base::<NameAndType, __optional_destruct_base<NameAndType>>::destroy(this)
    }
}

impl rt::Destroy for __optional_storage_base<ParseResult, __optional_destruct_base<ParseResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base<ParseResult, __optional_destruct_base<ParseResult>>) {
        __optional_storage_base::<ParseResult, __optional_destruct_base<ParseResult>>::destroy(this)
    }
}

impl rt::Destroy for __optional_storage_base<SourceFileMap, __optional_destruct_base<SourceFileMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base<SourceFileMap, __optional_destruct_base<SourceFileMap>>) {
        __optional_storage_base::<SourceFileMap, __optional_destruct_base<SourceFileMap>>::destroy(this)
    }
}

impl rt::Destroy for OptionalStorageBaseGenericType {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseGenericType) { OptionalStorageBaseGenericType::destroy(this) }
}

impl rt::Destroy for OptionalStorageBaseTypePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseTypePtr) { OptionalStorageBaseTypePtr::destroy(this) }
}

impl rt::Destroy for OptionalStorageBaseStringStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseStringStack) {
        OptionalStorageBaseStringStack::destroy_string_stack(this)
    }
}

impl rt::Destroy for OptionalStorageBaseDefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseDefinitionLocation) {
        OptionalStorageBaseDefinitionLocation::destroy(this)
    }
}

impl rt::Destroy for __optional_storage_base<TorqueMessage, __optional_destruct_base<TorqueMessage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base<TorqueMessage, __optional_destruct_base<TorqueMessage>>) {
        __optional_storage_base::<TorqueMessage, __optional_destruct_base<TorqueMessage>>::destroy(this)
    }
}

impl rt::Destroy for __optional_storage_base<VisitResult, __optional_destruct_base<VisitResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base<VisitResult, __optional_destruct_base<VisitResult>>) {
        __optional_storage_base::<VisitResult, __optional_destruct_base<VisitResult>>::destroy(this)
    }
}

impl rt::Destroy for __optional_storage_base<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __optional_storage_base<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>>,
    ) {
        let _hidden = rt::hide_thrown();
        __optional_storage_base::<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>>::destroy(this)
    }
}

impl __optional_copy_base<*const SpecializationDeclaration> {
    #[inline]
    pub unsafe fn with_in_place_t_and_specialization_declaration(
        p1: in_place_t,
        p2: *mut SpecializationDeclaration,
    ) -> Self {
        Self {
            base: __optional_storage_base::<
                *const SpecializationDeclaration,
                OptionalDestructBaseTrue<*const SpecializationDeclaration>,
            >::with_in_place_t_and_specialization_declaration(p1, p2),
        }
    }
}

impl __optional_copy_base<StorageCategory> {
    #[inline]
    pub unsafe fn new_storage_category() -> Self {
        Self { base: __optional_storage_base::<StorageCategory, OptionalDestructBaseTrue<StorageCategory>>::new_storage_category() }
    }
}

impl __optional_copy_base<BuiltinKind> {
    #[inline]
    pub unsafe fn new_builtin_kind() -> Self {
        Self { base: __optional_storage_base::<BuiltinKind, OptionalDestructBaseTrue<BuiltinKind>>::new_builtin_kind() }
    }
}

impl __optional_copy_base<ObjectSlotKind> {
    #[inline]
    pub unsafe fn new_object_slot_kind() -> Self {
        Self { base: __optional_storage_base::<ObjectSlotKind, OptionalDestructBaseTrue<ObjectSlotKind>>::new_object_slot_kind() }
    }
}

impl OptionalCopyBaseStringStack {
    #[inline]
    pub unsafe fn destroy_string_stack(this: *mut Self) {
        OptionalStorageBaseStringStack::destroy_string_stack(this as *mut OptionalStorageBaseStringStack);
    }
}

impl OptionalCopyBaseFalse<LocationReference, __optional_destruct_base<LocationReference>> {
    #[inline]
    pub unsafe fn construct_copy_location_reference(this: *mut Self, __opt: *const Self) {
        __optional_storage_base::<LocationReference, __optional_destruct_base<LocationReference>>::construct(
            this as *mut __optional_storage_base<LocationReference, __optional_destruct_base<LocationReference>>,
        );

        __optional_storage_base::<LocationReference, __optional_destruct_base<LocationReference>>::__construct_from_optional_copy_base(this as *mut __optional_storage_base<LocationReference, __optional_destruct_base<LocationReference>>, __opt);
    }
}

impl OptionalCopyBaseFalse<VisitResult, __optional_destruct_base<VisitResult>> {
    #[inline]
    pub unsafe fn construct_copy_visit_result(this: *mut Self, __opt: *const Self) {
        let made = __optional_storage_base::<VisitResult, __optional_destruct_base<VisitResult>>::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(__optional_storage_base<VisitResult, __optional_destruct_base<VisitResult>>, base.__engaged)
                + size_of::<bool>(),
        );

        __optional_storage_base::<VisitResult, __optional_destruct_base<VisitResult>>::__construct_from_optional_copy_base(this as *mut __optional_storage_base<VisitResult, __optional_destruct_base<VisitResult>>, __opt);
    }
}

impl rt::Destroy for OptionalCopyBaseFnFunction_19 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseFnFunction_19) { OptionalCopyBaseFnFunction_19::destroy(this) }
}

impl rt::Destroy for OptionalCopyBaseFalse<TupleUsizeString, __optional_destruct_base<TupleUsizeString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseFalse<TupleUsizeString, __optional_destruct_base<TupleUsizeString>>) {
        OptionalCopyBaseFalse::<TupleUsizeString, __optional_destruct_base<TupleUsizeString>>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyBaseFalse<TypeVector, __optional_destruct_base<TypeVector>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseFalse<TypeVector, __optional_destruct_base<TypeVector>>) {
        OptionalCopyBaseFalse::<TypeVector, __optional_destruct_base<TypeVector>>::destroy_2(this)
    }
}

impl rt::Destroy for OptionalCopyBaseTypeConstraint {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseTypeConstraint) { OptionalCopyBaseTypeConstraint::destroy_2(this) }
}

impl rt::Destroy for OptionalCopyBaseTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseTypeExpression) { OptionalCopyBaseTypeExpression::destroy_2(this) }
}

impl rt::Destroy for OptionalCopyBaseFalse<AnnotationParameter, __optional_destruct_base<AnnotationParameter>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut OptionalCopyBaseFalse<AnnotationParameter, __optional_destruct_base<AnnotationParameter>>,
    ) {
        OptionalCopyBaseFalse::<AnnotationParameter, __optional_destruct_base<AnnotationParameter>>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyBaseLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseLocalLabel) {
        let _hidden = rt::hide_thrown();
        OptionalCopyBaseLocalLabel::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyBaseFalse<BitField, __optional_destruct_base<BitField>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseFalse<BitField, __optional_destruct_base<BitField>>) {
        OptionalCopyBaseFalse::<BitField, __optional_destruct_base<BitField>>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyBaseFalse<CfgAssembler, __optional_destruct_base<CfgAssembler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseFalse<CfgAssembler, __optional_destruct_base<CfgAssembler>>) {
        OptionalCopyBaseFalse::<CfgAssembler, __optional_destruct_base<CfgAssembler>>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyBaseFalse<ImplicitParameters, __optional_destruct_base<ImplicitParameters>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut OptionalCopyBaseFalse<ImplicitParameters, __optional_destruct_base<ImplicitParameters>>,
    ) {
        OptionalCopyBaseFalse::<ImplicitParameters, __optional_destruct_base<ImplicitParameters>>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyBaseFalse<LocationReference, __optional_destruct_base<LocationReference>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut OptionalCopyBaseFalse<LocationReference, __optional_destruct_base<LocationReference>>,
    ) {
        OptionalCopyBaseFalse::<LocationReference, __optional_destruct_base<LocationReference>>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyBaseFalse<NameAndType, __optional_destruct_base<NameAndType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseFalse<NameAndType, __optional_destruct_base<NameAndType>>) {
        OptionalCopyBaseFalse::<NameAndType, __optional_destruct_base<NameAndType>>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyBaseFalse<ParseResult, __optional_destruct_base<ParseResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseFalse<ParseResult, __optional_destruct_base<ParseResult>>) {
        OptionalCopyBaseFalse::<ParseResult, __optional_destruct_base<ParseResult>>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyBaseFalse<SourceFileMap, __optional_destruct_base<SourceFileMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseFalse<SourceFileMap, __optional_destruct_base<SourceFileMap>>) {
        OptionalCopyBaseFalse::<SourceFileMap, __optional_destruct_base<SourceFileMap>>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyBaseGenericType {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseGenericType) { OptionalCopyBaseGenericType::destroy(this) }
}

impl rt::Destroy for OptionalCopyBaseType {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseType) { OptionalCopyBaseType::destroy(this) }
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

impl rt::Destroy for OptionalCopyBaseFalse<TorqueMessage, __optional_destruct_base<TorqueMessage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseFalse<TorqueMessage, __optional_destruct_base<TorqueMessage>>) {
        OptionalCopyBaseFalse::<TorqueMessage, __optional_destruct_base<TorqueMessage>>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyBaseFalse<VisitResult, __optional_destruct_base<VisitResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseFalse<VisitResult, __optional_destruct_base<VisitResult>>) {
        OptionalCopyBaseFalse::<VisitResult, __optional_destruct_base<VisitResult>>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyBaseFalse<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut OptionalCopyBaseFalse<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>>,
    ) {
        let _hidden = rt::hide_thrown();
        OptionalCopyBaseFalse::<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>>::destroy(this)
    }
}

impl OptionalMoveBaseTrue<*const SpecializationDeclaration, __optional_copy_base<*const SpecializationDeclaration>> {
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

impl OptionalMoveBaseTrue<StorageCategory, __optional_copy_base<StorageCategory>> {
    #[inline]
    pub unsafe fn new_storage_category() -> Self {
        Self { base: __optional_copy_base::<StorageCategory>::new_storage_category(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<BuiltinKind, __optional_copy_base<BuiltinKind>> {
    #[inline]
    pub unsafe fn new_builtin_kind() -> Self {
        Self { base: __optional_copy_base::<BuiltinKind>::new_builtin_kind(), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseTrue<ObjectSlotKind, __optional_copy_base<ObjectSlotKind>> {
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

impl __optional_move_base<LocationReference, __optional_destruct_base<LocationReference>> {
    #[inline]
    pub unsafe fn construct_copy_location_reference(this: *mut Self, other: *const Self) {
        OptionalCopyBaseFalse::<LocationReference, __optional_destruct_base<LocationReference>>::construct_copy_location_reference(this as *mut OptionalCopyBaseFalse<LocationReference, __optional_destruct_base<LocationReference>>, other as *const OptionalCopyBaseFalse<LocationReference, __optional_destruct_base<LocationReference>>);
    }

    #[inline]
    pub unsafe fn construct_move_location_reference(this: *mut Self, __opt: *mut Self) {
        OptionalCopyBaseFalse::<LocationReference, __optional_destruct_base<LocationReference>>::construct(
            this as *mut OptionalCopyBaseFalse<LocationReference, __optional_destruct_base<LocationReference>>,
        );
        __optional_storage_base::<LocationReference, __optional_destruct_base<LocationReference>>::__construct_from_optional_move_base(this as *mut __optional_storage_base<LocationReference, __optional_destruct_base<LocationReference>>, __opt);
    }
}

impl __optional_move_base<VisitResult, __optional_destruct_base<VisitResult>> {
    #[inline]
    pub unsafe fn construct_copy_visit_result(this: *mut Self, other: *const Self) {
        OptionalCopyBaseFalse::<VisitResult, __optional_destruct_base<VisitResult>>::construct_copy_visit_result(
            this as *mut OptionalCopyBaseFalse<VisitResult, __optional_destruct_base<VisitResult>>,
            other as *const OptionalCopyBaseFalse<VisitResult, __optional_destruct_base<VisitResult>>,
        );
    }

    #[inline]
    pub unsafe fn construct_move_visit_result(this: *mut Self, __opt: *mut Self) {
        let made = OptionalCopyBaseFalse::<VisitResult, __optional_destruct_base<VisitResult>>::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(OptionalCopyBaseFalse<VisitResult, __optional_destruct_base<VisitResult>>, base.base.__engaged)
                + size_of::<bool>(),
        );
        __optional_storage_base::<VisitResult, __optional_destruct_base<VisitResult>>::__construct_from_optional_move_base(this as *mut __optional_storage_base<VisitResult, __optional_destruct_base<VisitResult>>, __opt);
    }
}

impl __optional_move_base<BitField, __optional_destruct_base<BitField>> {
    #[inline]
    pub unsafe fn construct_move_bit_field(this: *mut Self, __opt: *mut Self) {
        let made = OptionalCopyBaseFalse::<BitField, __optional_destruct_base<BitField>>::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(OptionalCopyBaseFalse<BitField, __optional_destruct_base<BitField>>, base.base.__engaged)
                + size_of::<bool>(),
        );
        __optional_storage_base::<BitField, __optional_destruct_base<BitField>>::__construct_from(
            this as *mut __optional_storage_base<BitField, __optional_destruct_base<BitField>>,
            __opt,
        );
    }
}

impl rt::Destroy for OptionalMoveBaseFnFunction_19 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseFnFunction_19) { OptionalMoveBaseFnFunction_19::destroy(this) }
}

impl rt::Destroy for __optional_move_base<TupleUsizeString, __optional_destruct_base<TupleUsizeString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<TupleUsizeString, __optional_destruct_base<TupleUsizeString>>) {
        __optional_move_base::<TupleUsizeString, __optional_destruct_base<TupleUsizeString>>::destroy(this)
    }
}

impl rt::Destroy for __optional_move_base<TypeVector, __optional_destruct_base<TypeVector>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<TypeVector, __optional_destruct_base<TypeVector>>) {
        __optional_move_base::<TypeVector, __optional_destruct_base<TypeVector>>::destroy_2(this)
    }
}

impl rt::Destroy for OptionalMoveBaseTypeConstraint {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseTypeConstraint) { OptionalMoveBaseTypeConstraint::destroy_2(this) }
}

impl rt::Destroy for OptionalMoveBaseTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseTypeExpression) { OptionalMoveBaseTypeExpression::destroy_2(this) }
}

impl rt::Destroy for __optional_move_base<AnnotationParameter, __optional_destruct_base<AnnotationParameter>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __optional_move_base<AnnotationParameter, __optional_destruct_base<AnnotationParameter>>,
    ) {
        __optional_move_base::<AnnotationParameter, __optional_destruct_base<AnnotationParameter>>::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveBaseLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseLocalLabel) {
        let _hidden = rt::hide_thrown();
        OptionalMoveBaseLocalLabel::destroy(this)
    }
}

impl rt::Destroy for __optional_move_base<BitField, __optional_destruct_base<BitField>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<BitField, __optional_destruct_base<BitField>>) {
        __optional_move_base::<BitField, __optional_destruct_base<BitField>>::destroy(this)
    }
}

impl rt::Destroy for __optional_move_base<CfgAssembler, __optional_destruct_base<CfgAssembler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<CfgAssembler, __optional_destruct_base<CfgAssembler>>) {
        __optional_move_base::<CfgAssembler, __optional_destruct_base<CfgAssembler>>::destroy(this)
    }
}

impl rt::Destroy for __optional_move_base<ImplicitParameters, __optional_destruct_base<ImplicitParameters>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __optional_move_base<ImplicitParameters, __optional_destruct_base<ImplicitParameters>>,
    ) {
        __optional_move_base::<ImplicitParameters, __optional_destruct_base<ImplicitParameters>>::destroy(this)
    }
}

impl rt::Destroy for __optional_move_base<LocationReference, __optional_destruct_base<LocationReference>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<LocationReference, __optional_destruct_base<LocationReference>>) {
        __optional_move_base::<LocationReference, __optional_destruct_base<LocationReference>>::destroy(this)
    }
}

impl rt::Destroy for __optional_move_base<NameAndType, __optional_destruct_base<NameAndType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<NameAndType, __optional_destruct_base<NameAndType>>) {
        __optional_move_base::<NameAndType, __optional_destruct_base<NameAndType>>::destroy(this)
    }
}

impl rt::Destroy for __optional_move_base<ParseResult, __optional_destruct_base<ParseResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<ParseResult, __optional_destruct_base<ParseResult>>) {
        __optional_move_base::<ParseResult, __optional_destruct_base<ParseResult>>::destroy(this)
    }
}

impl rt::Destroy for __optional_move_base<SourceFileMap, __optional_destruct_base<SourceFileMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<SourceFileMap, __optional_destruct_base<SourceFileMap>>) {
        __optional_move_base::<SourceFileMap, __optional_destruct_base<SourceFileMap>>::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveBaseGenericType {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseGenericType) { OptionalMoveBaseGenericType::destroy(this) }
}

impl rt::Destroy for OptionalMoveBaseTypePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseTypePtr) { OptionalMoveBaseTypePtr::destroy(this) }
}

impl rt::Destroy for OptionalMoveBaseStringStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseStringStack) {
        OptionalMoveBaseStringStack::destroy_string_stack(this)
    }
}

impl rt::Destroy for OptionalMoveBaseDefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseDefinitionLocation) {
        OptionalMoveBaseDefinitionLocation::destroy(this)
    }
}

impl rt::Destroy for __optional_move_base<TorqueMessage, __optional_destruct_base<TorqueMessage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<TorqueMessage, __optional_destruct_base<TorqueMessage>>) {
        __optional_move_base::<TorqueMessage, __optional_destruct_base<TorqueMessage>>::destroy(this)
    }
}

impl rt::Destroy for __optional_move_base<VisitResult, __optional_destruct_base<VisitResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<VisitResult, __optional_destruct_base<VisitResult>>) {
        __optional_move_base::<VisitResult, __optional_destruct_base<VisitResult>>::destroy(this)
    }
}

impl rt::Destroy for __optional_move_base<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>>) {
        let _hidden = rt::hide_thrown();
        __optional_move_base::<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>>::destroy(this)
    }
}

impl OptionalCopyAssignBaseTrue<*const SpecializationDeclaration> {
    #[inline]
    pub unsafe fn with_in_place_t_and_specialization_declaration(
        p1: in_place_t,
        p2: *mut SpecializationDeclaration,
    ) -> Self {
        Self {
            base: OptionalMoveBaseTrue::<
                *const SpecializationDeclaration,
                __optional_copy_base<*const SpecializationDeclaration>,
            >::with_in_place_t_and_specialization_declaration(p1, p2),
        }
    }
}

impl OptionalCopyAssignBaseTrue<StorageCategory> {
    #[inline]
    pub unsafe fn new_storage_category() -> Self {
        Self {
            base: OptionalMoveBaseTrue::<StorageCategory, __optional_copy_base<StorageCategory>>::new_storage_category(
            ),
        }
    }
}

impl OptionalCopyAssignBaseTrue<BuiltinKind> {
    #[inline]
    pub unsafe fn new_builtin_kind() -> Self {
        Self { base: OptionalMoveBaseTrue::<BuiltinKind, __optional_copy_base<BuiltinKind>>::new_builtin_kind() }
    }
}

impl OptionalCopyAssignBaseTrue<ObjectSlotKind> {
    #[inline]
    pub unsafe fn new_object_slot_kind() -> Self {
        Self {
            base: OptionalMoveBaseTrue::<ObjectSlotKind, __optional_copy_base<ObjectSlotKind>>::new_object_slot_kind(),
        }
    }
}

impl __optional_copy_assign_base<Stack<string>, OptionalMoveBaseStringStack> {
    #[inline]
    pub unsafe fn destroy_string_stack(this: *mut Self) {
        OptionalMoveBaseStringStack::destroy_string_stack(this as *mut OptionalMoveBaseStringStack);
    }
}

impl OptionalCopyAssignBaseLocationReference {
    #[inline]
    pub unsafe fn construct_copy_location_reference(this: *mut Self, other: *const Self) {
        __optional_move_base::<LocationReference, __optional_destruct_base<LocationReference>>::construct_copy_location_reference(this as *mut __optional_move_base<LocationReference, __optional_destruct_base<LocationReference>>, other as *const __optional_move_base<LocationReference, __optional_destruct_base<LocationReference>>);
    }

    #[inline]
    pub unsafe fn construct_move_location_reference(this: *mut Self, other: *mut Self) {
        __optional_move_base::<LocationReference, __optional_destruct_base<LocationReference>>::construct_move_location_reference(this as *mut __optional_move_base<LocationReference, __optional_destruct_base<LocationReference>>, other as *mut __optional_move_base<LocationReference, __optional_destruct_base<LocationReference>>);
    }
}

impl OptionalCopyAssignBaseVisitResult {
    #[inline]
    pub unsafe fn construct_copy_visit_result(this: *mut Self, other: *const Self) {
        __optional_move_base::<VisitResult, __optional_destruct_base<VisitResult>>::construct_copy_visit_result(
            this as *mut __optional_move_base<VisitResult, __optional_destruct_base<VisitResult>>,
            other as *const __optional_move_base<VisitResult, __optional_destruct_base<VisitResult>>,
        );
    }

    #[inline]
    pub unsafe fn construct_move_visit_result(this: *mut Self, other: *mut Self) {
        __optional_move_base::<VisitResult, __optional_destruct_base<VisitResult>>::construct_move_visit_result(
            this as *mut __optional_move_base<VisitResult, __optional_destruct_base<VisitResult>>,
            other as *mut __optional_move_base<VisitResult, __optional_destruct_base<VisitResult>>,
        );
    }
}

impl OptionalCopyAssignBaseBitField {
    #[inline]
    pub unsafe fn construct_move_bit_field(this: *mut Self, other: *mut Self) {
        __optional_move_base::<BitField, __optional_destruct_base<BitField>>::construct_move_bit_field(
            this as *mut __optional_move_base<BitField, __optional_destruct_base<BitField>>,
            other as *mut __optional_move_base<BitField, __optional_destruct_base<BitField>>,
        );
    }
}

impl __optional_copy_assign_base<pair<i32, i32>, OptionalMoveBaseI32Pair> {
    #[inline]
    pub unsafe fn assign_i32(this: *mut Self, __opt: *const Self) -> *mut Self {
        OptionalStorageBaseI32Pair::__assign_from_i32(&raw mut (*this).base.base.base, __opt);
        this
    }
}

impl OptionalCopyAssignBaseStringBasicString {
    #[inline]
    pub unsafe fn assign_string(this: *mut Self, __opt: *const Self) -> *mut Self {
        __optional_storage_base::<string, __optional_destruct_base<string>>::__assign_from_string_optional_copy_assign_base(&raw mut (*this).base.base.base, __opt);
        this
    }
}

impl rt::Destroy for __optional_copy_assign_base<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __optional_copy_assign_base<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19>,
    ) {
        __optional_copy_assign_base::<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseUsizeTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseUsizeTuple) { OptionalCopyAssignBaseUsizeTuple::destroy(this) }
}

impl rt::Destroy for OptionalCopyAssignBaseTypeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseTypeVector) { OptionalCopyAssignBaseTypeVector::destroy_2(this) }
}

impl rt::Destroy for OptionalCopyAssignBaseTypeConstraint {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseTypeConstraint) {
        OptionalCopyAssignBaseTypeConstraint::destroy_2(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseTypeExpression) {
        OptionalCopyAssignBaseTypeExpression::destroy_2(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseAnnotationParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseAnnotationParameter) {
        OptionalCopyAssignBaseAnnotationParameter::destroy(this)
    }
}

impl rt::Destroy for __optional_copy_assign_base<Binding<LocalLabel>, OptionalMoveBaseLocalLabel> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base<Binding<LocalLabel>, OptionalMoveBaseLocalLabel>) {
        let _hidden = rt::hide_thrown();
        __optional_copy_assign_base::<Binding<LocalLabel>, OptionalMoveBaseLocalLabel>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseBitField {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseBitField) { OptionalCopyAssignBaseBitField::destroy(this) }
}

impl rt::Destroy for OptionalCopyAssignBaseCfgAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseCfgAssembler) {
        OptionalCopyAssignBaseCfgAssembler::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseImplicitParameters {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseImplicitParameters) {
        OptionalCopyAssignBaseImplicitParameters::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseLocationReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseLocationReference) {
        OptionalCopyAssignBaseLocationReference::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseNameAndType {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseNameAndType) { OptionalCopyAssignBaseNameAndType::destroy(this) }
}

impl rt::Destroy for OptionalCopyAssignBaseParseResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseParseResult) { OptionalCopyAssignBaseParseResult::destroy(this) }
}

impl rt::Destroy for OptionalCopyAssignBaseSourceFileMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseSourceFileMap) {
        OptionalCopyAssignBaseSourceFileMap::destroy(this)
    }
}

impl rt::Destroy for __optional_copy_assign_base<SpecializationKey<GenericType>, OptionalMoveBaseGenericType> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __optional_copy_assign_base<SpecializationKey<GenericType>, OptionalMoveBaseGenericType>,
    ) {
        __optional_copy_assign_base::<SpecializationKey<GenericType>, OptionalMoveBaseGenericType>::destroy(this)
    }
}

impl rt::Destroy for __optional_copy_assign_base<Stack<*const Type>, OptionalMoveBaseTypePtr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base<Stack<*const Type>, OptionalMoveBaseTypePtr>) {
        __optional_copy_assign_base::<Stack<*const Type>, OptionalMoveBaseTypePtr>::destroy(this)
    }
}

impl rt::Destroy for __optional_copy_assign_base<Stack<string>, OptionalMoveBaseStringStack> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base<Stack<string>, OptionalMoveBaseStringStack>) {
        __optional_copy_assign_base::<Stack<string>, OptionalMoveBaseStringStack>::destroy_string_stack(this)
    }
}

impl rt::Destroy for __optional_copy_assign_base<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __optional_copy_assign_base<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation>,
    ) {
        __optional_copy_assign_base::<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation>::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseTorqueMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseTorqueMessage) {
        OptionalCopyAssignBaseTorqueMessage::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseVisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseVisitResult) { OptionalCopyAssignBaseVisitResult::destroy(this) }
}

impl rt::Destroy for OptionalCopyAssignBaseIncludeGuardScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseIncludeGuardScope) {
        let _hidden = rt::hide_thrown();
        OptionalCopyAssignBaseIncludeGuardScope::destroy(this)
    }
}

impl OptionalMoveAssignBaseTrue<*const SpecializationDeclaration> {
    #[inline]
    pub unsafe fn with_in_place_t_and_specialization_declaration(
        p1: in_place_t,
        p2: *mut SpecializationDeclaration,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<*const SpecializationDeclaration>::with_in_place_t_and_specialization_declaration(p1, p2) }
    }
}

impl OptionalMoveAssignBaseTrue<StorageCategory> {
    #[inline]
    pub unsafe fn new_storage_category() -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<StorageCategory>::new_storage_category() }
    }
}

impl OptionalMoveAssignBaseTrue<BuiltinKind> {
    #[inline]
    pub unsafe fn new_builtin_kind() -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<BuiltinKind>::new_builtin_kind() }
    }
}

impl OptionalMoveAssignBaseTrue<ObjectSlotKind> {
    #[inline]
    pub unsafe fn new_object_slot_kind() -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<ObjectSlotKind>::new_object_slot_kind() }
    }
}

impl __optional_move_assign_base<Stack<string>, OptionalMoveBaseStringStack> {
    #[inline]
    pub unsafe fn destroy_string_stack(this: *mut Self) {
        __optional_copy_assign_base::<Stack<string>, OptionalMoveBaseStringStack>::destroy_string_stack(
            this as *mut __optional_copy_assign_base<Stack<string>, OptionalMoveBaseStringStack>,
        );
    }

    #[inline]
    pub unsafe fn assign_move_string_stack(this: *mut Self, __opt: *mut Self) -> *mut Self {
        OptionalStorageBaseStringStack::__assign_from_string_stack(&raw mut (*this).base.base.base.base, __opt);
        this
    }
}

impl OptionalMoveAssignBaseLocationReference {
    #[inline]
    pub unsafe fn construct_copy_location_reference(this: *mut Self, __opt: *const Self) {
        OptionalCopyAssignBaseLocationReference::construct_copy_location_reference(
            this as *mut OptionalCopyAssignBaseLocationReference,
            __opt as *const OptionalCopyAssignBaseLocationReference,
        );
    }

    #[inline]
    pub unsafe fn construct_move_location_reference(this: *mut Self, other: *mut Self) {
        OptionalCopyAssignBaseLocationReference::construct_move_location_reference(
            this as *mut OptionalCopyAssignBaseLocationReference,
            other as *mut OptionalCopyAssignBaseLocationReference,
        );
    }
}

impl OptionalMoveAssignBaseVisitResult {
    #[inline]
    pub unsafe fn construct_copy_visit_result(this: *mut Self, __opt: *const Self) {
        OptionalCopyAssignBaseVisitResult::construct_copy_visit_result(
            this as *mut OptionalCopyAssignBaseVisitResult,
            __opt as *const OptionalCopyAssignBaseVisitResult,
        );
    }

    #[inline]
    pub unsafe fn construct_move_visit_result(this: *mut Self, other: *mut Self) {
        OptionalCopyAssignBaseVisitResult::construct_move_visit_result(
            this as *mut OptionalCopyAssignBaseVisitResult,
            other as *mut OptionalCopyAssignBaseVisitResult,
        );
    }

    #[inline]
    pub unsafe fn assign_move_visit_result(this: *mut Self, __opt: *mut Self) -> *mut Self {
        __optional_storage_base::<VisitResult, __optional_destruct_base<VisitResult>>::__assign_from_visit_result(
            this as *mut __optional_storage_base<VisitResult, __optional_destruct_base<VisitResult>>,
            __opt,
        );
        this
    }
}

impl OptionalMoveAssignBaseBitField {
    #[inline]
    pub unsafe fn construct_move_bit_field(this: *mut Self, other: *mut Self) {
        OptionalCopyAssignBaseBitField::construct_move_bit_field(
            this as *mut OptionalCopyAssignBaseBitField,
            other as *mut OptionalCopyAssignBaseBitField,
        );
    }

    #[inline]
    pub unsafe fn assign_move_bit_field(this: *mut Self, __opt: *mut Self) -> *mut Self {
        __optional_storage_base::<BitField, __optional_destruct_base<BitField>>::__assign_from_optional_move_assign_base(this as *mut __optional_storage_base<BitField, __optional_destruct_base<BitField>>, __opt);
        this
    }
}

impl OptionalMoveAssignBaseStringBasicString {
    #[inline]
    pub unsafe fn assign_string(this: *mut Self, other: *const Self) -> *mut Self {
        OptionalCopyAssignBaseStringBasicString::assign_string(
            this as *mut OptionalCopyAssignBaseStringBasicString,
            other as *const OptionalCopyAssignBaseStringBasicString,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_move_string_basic_string(this: *mut Self, __opt: *mut Self) -> *mut Self {
        __optional_storage_base::<string, __optional_destruct_base<string>>::__assign_from_optional_move_assign_base(
            &raw mut (*this).base.base.base.base,
            __opt,
        );
        this
    }
}

impl OptionalMoveAssignBaseTypeVector {
    #[inline]
    pub unsafe fn assign_move_type_vector(this: *mut Self, __opt: *mut Self) -> *mut Self {
        __optional_storage_base::<TypeVector, __optional_destruct_base<TypeVector>>::__assign_from_type_vector(
            &raw mut (*this).base.base.base.base,
            __opt,
        );
        this
    }
}

impl rt::Destroy for __optional_move_assign_base<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __optional_move_assign_base<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19>,
    ) {
        __optional_move_assign_base::<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19>::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseStringBasicString {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseStringBasicString) {
        OptionalMoveAssignBaseStringBasicString::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseUsizeTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseUsizeTuple) { OptionalMoveAssignBaseUsizeTuple::destroy(this) }
}

impl rt::Destroy for OptionalMoveAssignBaseTypeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseTypeVector) { OptionalMoveAssignBaseTypeVector::destroy_2(this) }
}

impl rt::Destroy for OptionalMoveAssignBaseTypeConstraint {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseTypeConstraint) {
        OptionalMoveAssignBaseTypeConstraint::destroy_2(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseTypeExpression) {
        OptionalMoveAssignBaseTypeExpression::destroy_2(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseAnnotationParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseAnnotationParameter) {
        OptionalMoveAssignBaseAnnotationParameter::destroy(this)
    }
}

impl rt::Destroy for __optional_move_assign_base<Binding<LocalLabel>, OptionalMoveBaseLocalLabel> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base<Binding<LocalLabel>, OptionalMoveBaseLocalLabel>) {
        let _hidden = rt::hide_thrown();
        __optional_move_assign_base::<Binding<LocalLabel>, OptionalMoveBaseLocalLabel>::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseBitField {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseBitField) { OptionalMoveAssignBaseBitField::destroy(this) }
}

impl rt::Destroy for OptionalMoveAssignBaseCfgAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseCfgAssembler) {
        OptionalMoveAssignBaseCfgAssembler::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseImplicitParameters {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseImplicitParameters) {
        OptionalMoveAssignBaseImplicitParameters::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseLocationReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseLocationReference) {
        OptionalMoveAssignBaseLocationReference::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseNameAndType {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseNameAndType) { OptionalMoveAssignBaseNameAndType::destroy(this) }
}

impl rt::Destroy for OptionalMoveAssignBaseParseResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseParseResult) { OptionalMoveAssignBaseParseResult::destroy(this) }
}

impl rt::Destroy for OptionalMoveAssignBaseSourceFileMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseSourceFileMap) {
        OptionalMoveAssignBaseSourceFileMap::destroy(this)
    }
}

impl rt::Destroy for __optional_move_assign_base<SpecializationKey<GenericType>, OptionalMoveBaseGenericType> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __optional_move_assign_base<SpecializationKey<GenericType>, OptionalMoveBaseGenericType>,
    ) {
        __optional_move_assign_base::<SpecializationKey<GenericType>, OptionalMoveBaseGenericType>::destroy(this)
    }
}

impl rt::Destroy for __optional_move_assign_base<Stack<*const Type>, OptionalMoveBaseTypePtr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base<Stack<*const Type>, OptionalMoveBaseTypePtr>) {
        __optional_move_assign_base::<Stack<*const Type>, OptionalMoveBaseTypePtr>::destroy(this)
    }
}

impl rt::Destroy for __optional_move_assign_base<Stack<string>, OptionalMoveBaseStringStack> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_assign_base<Stack<string>, OptionalMoveBaseStringStack>) {
        __optional_move_assign_base::<Stack<string>, OptionalMoveBaseStringStack>::destroy_string_stack(this)
    }
}

impl rt::Destroy for __optional_move_assign_base<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __optional_move_assign_base<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation>,
    ) {
        __optional_move_assign_base::<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation>::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseTorqueMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseTorqueMessage) {
        OptionalMoveAssignBaseTorqueMessage::destroy(this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseVisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseVisitResult) { OptionalMoveAssignBaseVisitResult::destroy(this) }
}

impl rt::Destroy for OptionalMoveAssignBaseIncludeGuardScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseIncludeGuardScope) {
        let _hidden = rt::hide_thrown();
        OptionalMoveAssignBaseIncludeGuardScope::destroy(this)
    }
}

impl optional_2<Stack<string>, OptionalMoveBaseStringStack> {
    #[inline]
    pub unsafe fn destroy_string_stack(this: *mut Self) {
        __optional_move_assign_base::<Stack<string>, OptionalMoveBaseStringStack>::destroy_string_stack(
            this as *mut __optional_move_assign_base<Stack<string>, OptionalMoveBaseStringStack>,
        );
    }

    #[inline]
    pub unsafe fn assign_move_string_stack(this: *mut Self, other: *mut Self) -> *mut Self {
        __optional_move_assign_base::<Stack<string>, OptionalMoveBaseStringStack>::assign_move_string_stack(
            this as *mut __optional_move_assign_base<Stack<string>, OptionalMoveBaseStringStack>,
            other as *mut __optional_move_assign_base<Stack<string>, OptionalMoveBaseStringStack>,
        );
        this
    }
}

impl OptionalLocationReference {
    #[inline]
    pub unsafe fn construct_copy_location_reference(this: *mut Self, other: *const Self) {
        OptionalMoveAssignBaseLocationReference::construct_copy_location_reference(
            this as *mut OptionalMoveAssignBaseLocationReference,
            other as *const OptionalMoveAssignBaseLocationReference,
        );
    }

    #[inline]
    pub unsafe fn construct_move_location_reference(this: *mut Self, other: *mut Self) {
        OptionalMoveAssignBaseLocationReference::construct_move_location_reference(
            this as *mut OptionalMoveAssignBaseLocationReference,
            other as *mut OptionalMoveAssignBaseLocationReference,
        );
    }
}

impl OptionalVisitResult {
    #[inline]
    pub unsafe fn construct_copy_visit_result(this: *mut Self, other: *const Self) {
        OptionalMoveAssignBaseVisitResult::construct_copy_visit_result(
            this as *mut OptionalMoveAssignBaseVisitResult,
            other as *const OptionalMoveAssignBaseVisitResult,
        );
    }

    #[inline]
    pub unsafe fn construct_move_visit_result(this: *mut Self, other: *mut Self) {
        OptionalMoveAssignBaseVisitResult::construct_move_visit_result(
            this as *mut OptionalMoveAssignBaseVisitResult,
            other as *mut OptionalMoveAssignBaseVisitResult,
        );
    }

    #[inline]
    pub unsafe fn assign_move_visit_result(this: *mut Self, other: *mut Self) -> *mut Self {
        OptionalMoveAssignBaseVisitResult::assign_move_visit_result(
            this as *mut OptionalMoveAssignBaseVisitResult,
            other as *mut OptionalMoveAssignBaseVisitResult,
        );
        this
    }

    /// LWG2756
    #[inline]
    pub unsafe fn assign_v_visit_result(this: *mut Self, __v: *mut VisitResult) -> *mut Self {
        if __optional_storage_base::<VisitResult, __optional_destruct_base<VisitResult>>::has_value(
            this as *const __optional_storage_base<VisitResult, __optional_destruct_base<VisitResult>>,
        ) {
            VisitResult::assign(
                __optional_storage_base::<VisitResult, __optional_destruct_base<VisitResult>>::__get_mut(
                    this as *mut __optional_storage_base<VisitResult, __optional_destruct_base<VisitResult>>,
                ),
                __v,
            );
        } else {
            __optional_storage_base::<VisitResult, __optional_destruct_base<VisitResult>>::__construct_visit_result(
                this as *mut __optional_storage_base<VisitResult, __optional_destruct_base<VisitResult>>,
                __v,
            );
        }
        this
    }
}

impl OptionalBitField {
    #[inline]
    pub unsafe fn construct_move_bit_field(this: *mut Self, other: *mut Self) {
        OptionalMoveAssignBaseBitField::construct_move_bit_field(
            this as *mut OptionalMoveAssignBaseBitField,
            other as *mut OptionalMoveAssignBaseBitField,
        );
    }

    #[inline]
    pub unsafe fn assign_move_bit_field(this: *mut Self, other: *mut Self) -> *mut Self {
        OptionalMoveAssignBaseBitField::assign_move_bit_field(
            this as *mut OptionalMoveAssignBaseBitField,
            other as *mut OptionalMoveAssignBaseBitField,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_v_bit_field(this: *mut Self, __v: *mut BitField) -> *mut Self {
        if __optional_storage_base::<BitField, __optional_destruct_base<BitField>>::has_value(
            this as *const __optional_storage_base<BitField, __optional_destruct_base<BitField>>,
        ) {
            BitField::assign_move(
                __optional_storage_base::<BitField, __optional_destruct_base<BitField>>::__get_mut(
                    this as *mut __optional_storage_base<BitField, __optional_destruct_base<BitField>>,
                ),
                __v,
            );
        } else {
            __optional_storage_base::<BitField, __optional_destruct_base<BitField>>::__construct_6::<*mut BitField>(
                this as *mut __optional_storage_base<BitField, __optional_destruct_base<BitField>>,
                __v,
            );
        }
        this
    }
}

impl optional<StorageCategory> {
    #[inline]
    pub unsafe fn from_nullopt_t_storage_category(p1: nullopt_t) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<StorageCategory>::new_storage_category() }
    }
}

impl optional<BuiltinKind> {
    #[inline]
    pub unsafe fn from_nullopt_t_builtin_kind(p1: nullopt_t) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<BuiltinKind>::new_builtin_kind() }
    }
}

impl optional<ObjectSlotKind> {
    #[inline]
    pub unsafe fn from_nullopt_t_object_slot_kind(p1: nullopt_t) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<ObjectSlotKind>::new_object_slot_kind() }
    }
}

impl optional<*const SpecializationDeclaration> {
    #[inline]
    pub unsafe fn from_v_specialization_declaration(__v: *mut SpecializationDeclaration) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<*const SpecializationDeclaration>::with_in_place_t_and_specialization_declaration(IN_PLACE, __v) }
    }
}

impl OptionalStringBasicString {
    #[inline]
    pub unsafe fn from_v_string(__v: *const string) -> Self {
        Self {
            base: OptionalMoveAssignBaseStringBasicString::with_in_place_t::<*const string, string>(IN_PLACE, __v),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn assign_optional_string(this: *mut Self, other: *const Self) -> *mut Self {
        OptionalMoveAssignBaseStringBasicString::assign_string(
            this as *mut OptionalMoveAssignBaseStringBasicString,
            other as *const OptionalMoveAssignBaseStringBasicString,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_move_string_basic_string(this: *mut Self, other: *mut Self) -> *mut Self {
        OptionalMoveAssignBaseStringBasicString::assign_move_string_basic_string(
            this as *mut OptionalMoveAssignBaseStringBasicString,
            other as *mut OptionalMoveAssignBaseStringBasicString,
        );
        this
    }

    #[inline]
    pub unsafe fn value_mut_string(this: *mut Self) -> *mut string {
        if !__optional_storage_base::<string, __optional_destruct_base<string>>::has_value(
            &raw const (*this).base.base.base.base.base,
        ) {
            __throw_bad_optional_access();
        }
        __optional_storage_base::<string, __optional_destruct_base<string>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl optional<*const Callable> {
    /// LWG2756: conditionally explicit conversion from optional<_Up>&&
    #[inline]
    pub unsafe fn from_optional(__v: *mut optional<*mut Callable>) -> Self {
        let mut this = Self { base: OptionalMoveAssignBaseTrue::<*const Callable>::new_2() };
        __optional_storage_base::<*const Callable, OptionalDestructBaseTrue<*const Callable>>::__construct_from(
            &raw mut this.base.base.base.base.base,
            __v,
        );
        this
    }
}

impl OptionalTypeVector {
    #[inline]
    pub unsafe fn assign_move_type_vector(this: *mut Self, other: *mut Self) -> *mut Self {
        OptionalMoveAssignBaseTypeVector::assign_move_type_vector(
            this as *mut OptionalMoveAssignBaseTypeVector,
            other as *mut OptionalMoveAssignBaseTypeVector,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_v_type_vector(this: *mut Self, __v: *mut TypeVector) -> *mut Self {
        if __optional_storage_base::<TypeVector, __optional_destruct_base<TypeVector>>::has_value(
            &raw const (*this).base.base.base.base.base,
        ) {
            TypeVector::assign_x_2(
                __optional_storage_base::<TypeVector, __optional_destruct_base<TypeVector>>::__get_mut(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base::<TypeVector, __optional_destruct_base<TypeVector>>::__construct_type_vector(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl OptionalTypeConstraint {
    #[inline]
    pub unsafe fn assign_v_type_constraint(
        this: *mut Self,
        __v: *mut vector<TypeConstraint, allocator<TypeConstraint>>,
    ) -> *mut Self {
        if OptionalStorageBaseTypeConstraint::has_value(&raw const (*this).base.base.base.base.base) {
            vector::<TypeConstraint, allocator<TypeConstraint>>::assign_move_move_2(
                OptionalStorageBaseTypeConstraint::__get_mut(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            OptionalStorageBaseTypeConstraint::__construct_6::<*mut vector<TypeConstraint, allocator<TypeConstraint>>>(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl optional<ClassFieldIndexInfo> {
    #[inline]
    pub unsafe fn assign_v_class_field_index_info(this: *mut Self, __v: ClassFieldIndexInfo) -> *mut Self {
        if __optional_storage_base::<ClassFieldIndexInfo, OptionalDestructBaseTrue<ClassFieldIndexInfo>>::has_value_2(
            &raw const (*this).base.base.base.base.base,
        ) {
            *__optional_storage_base::<ClassFieldIndexInfo, OptionalDestructBaseTrue<ClassFieldIndexInfo>>::__get_mut(
                &raw mut (*this).base.base.base.base.base,
            ) = __v;
        } else {
            __optional_storage_base::<ClassFieldIndexInfo, OptionalDestructBaseTrue<ClassFieldIndexInfo>>::__construct_5(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

impl optional<SourcePosition> {
    #[inline]
    pub unsafe fn assign_v_source_position(this: *mut Self, __v: *mut SourcePosition) -> *mut Self {
        if __optional_storage_base::<SourcePosition, OptionalDestructBaseTrue<SourcePosition>>::has_value_2(
            &raw const (*this).base.base.base.base.base,
        ) {
            *__optional_storage_base::<SourcePosition, OptionalDestructBaseTrue<SourcePosition>>::__get_mut(
                &raw mut (*this).base.base.base.base.base,
            ) = *__v;
        } else {
            __optional_storage_base::<SourcePosition, OptionalDestructBaseTrue<SourcePosition>>::__construct_source_position(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

impl OptionalTorqueMessage {
    #[inline]
    pub unsafe fn assign_v_torque_message(this: *mut Self, __v: *mut TorqueMessage) -> *mut Self {
        if __optional_storage_base::<TorqueMessage, __optional_destruct_base<TorqueMessage>>::has_value(
            this as *const __optional_storage_base<TorqueMessage, __optional_destruct_base<TorqueMessage>>,
        ) {
            TorqueMessage::assign(
                __optional_storage_base::<TorqueMessage, __optional_destruct_base<TorqueMessage>>::__get_mut(
                    this as *mut __optional_storage_base<TorqueMessage, __optional_destruct_base<TorqueMessage>>,
                ),
                __v,
            );
        } else {
            __optional_storage_base::<TorqueMessage, __optional_destruct_base<TorqueMessage>>::__construct_ref(
                this as *mut __optional_storage_base<TorqueMessage, __optional_destruct_base<TorqueMessage>>,
                __v,
            );
        }
        this
    }
}

impl optional_2<Binding<LocalLabel>, OptionalMoveBaseLocalLabel> {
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
        OptionalStorageBaseLocalLabel::__construct_str(
            this as *mut OptionalStorageBaseLocalLabel,
            *__args,
            *__args_2,
            __args_3,
        );
        OptionalStorageBaseLocalLabel::__get_mut(this as *mut OptionalStorageBaseLocalLabel)
    }
}

impl OptionalIncludeGuardScope {
    #[inline]
    pub unsafe fn emplace_file(
        this: *mut Self,
        __args: *mut *mut File,
        __args_2: *mut string,
    ) -> *mut IncludeGuardScope {
        __optional_destruct_base::<IncludeGuardScope>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>>::__construct_string(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            __args_2,
        );
        __optional_storage_base::<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl MaybeSpecializationKey {
    #[inline]
    pub unsafe fn value_generic_type(this: *const Self) -> *const SpecializationKey<GenericType> {
        if !OptionalStorageBaseGenericType::has_value(&raw const (*this).base.base.base.base.base) {
            __throw_bad_optional_access();
        }
        OptionalStorageBaseGenericType::__get(&raw const (*this).base.base.base.base.base)
    }
}

impl optional<*const Type> {
    #[inline]
    pub unsafe fn value_or_type(this: *const Self, __v: *mut *mut rt::c_void) -> *const Type {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<*const Type, OptionalDestructBaseTrue<*const Type>>::__get(
                &raw const (*this).base.base.base.base.base,
            )
        } else {
            std::ptr::null::<Type>()
        }
    }
}

impl optional<*const AggregateType> {
    #[inline]
    pub unsafe fn value_or_move_aggregate_type(this: *mut Self, __v: *mut *mut rt::c_void) -> *const AggregateType {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<*const AggregateType, OptionalDestructBaseTrue<*const AggregateType>>::__get_mut(
                &raw mut (*this).base.base.base.base.base,
            )
        } else {
            std::ptr::null::<AggregateType>()
        }
    }
}

impl rt::Destroy for optional_2<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19>) {
        optional_2::<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19>::destroy(this)
    }
}

impl rt::Destroy for OptionalUsizeTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalUsizeTuple) { OptionalUsizeTuple::destroy(this) }
}

impl rt::Destroy for OptionalTypeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTypeVector) { OptionalTypeVector::destroy_3(this) }
}

impl rt::Destroy for OptionalTypeConstraint {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTypeConstraint) { OptionalTypeConstraint::destroy_3(this) }
}

impl rt::Destroy for OptionalTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTypeExpression) { OptionalTypeExpression::destroy_3(this) }
}

impl rt::Destroy for OptionalAnnotationParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAnnotationParameter) { OptionalAnnotationParameter::destroy(this) }
}

impl rt::Destroy for optional_2<Binding<LocalLabel>, OptionalMoveBaseLocalLabel> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<Binding<LocalLabel>, OptionalMoveBaseLocalLabel>) {
        let _hidden = rt::hide_thrown();
        optional_2::<Binding<LocalLabel>, OptionalMoveBaseLocalLabel>::destroy(this)
    }
}

impl rt::Destroy for OptionalBitField {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalBitField) { OptionalBitField::destroy(this) }
}

impl rt::Destroy for OptionalCfgAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCfgAssembler) { OptionalCfgAssembler::destroy(this) }
}

impl rt::Destroy for OptionalImplicitParameters {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalImplicitParameters) { OptionalImplicitParameters::destroy(this) }
}

impl rt::Destroy for OptionalLocationReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalLocationReference) { OptionalLocationReference::destroy(this) }
}

impl rt::Destroy for OptionalParseResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalParseResult) { OptionalParseResult::destroy(this) }
}

impl rt::Destroy for OptionalSourceFileMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalSourceFileMap) { OptionalSourceFileMap::destroy(this) }
}

impl rt::Destroy for MaybeSpecializationKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaybeSpecializationKey) { MaybeSpecializationKey::destroy(this) }
}

impl rt::Destroy for optional_2<Stack<*const Type>, OptionalMoveBaseTypePtr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<Stack<*const Type>, OptionalMoveBaseTypePtr>) {
        optional_2::<Stack<*const Type>, OptionalMoveBaseTypePtr>::destroy(this)
    }
}

impl rt::Destroy for optional_2<Stack<string>, OptionalMoveBaseStringStack> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<Stack<string>, OptionalMoveBaseStringStack>) {
        optional_2::<Stack<string>, OptionalMoveBaseStringStack>::destroy_string_stack(this)
    }
}

impl rt::Destroy for optional_2<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation>) {
        optional_2::<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation>::destroy(this)
    }
}

impl rt::Destroy for OptionalTorqueMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTorqueMessage) { OptionalTorqueMessage::destroy(this) }
}

impl rt::Destroy for OptionalVisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalVisitResult) { OptionalVisitResult::destroy(this) }
}

impl rt::Destroy for OptionalIncludeGuardScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalIncludeGuardScope) {
        let _hidden = rt::hide_thrown();
        OptionalIncludeGuardScope::destroy(this)
    }
}
