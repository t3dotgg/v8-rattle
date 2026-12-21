//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/comparison.h, third_party/libc++/src/include/__optional/optional.h

use std::marker::PhantomData;
use crate::lib::functional::function;
use crate::lib::memory::{__construct_at_with_2_args_4, __construct_at_with_3_args_2, allocator};
use crate::lib::optional::{
    MaybeSpecializationKey, OptionalAnnotationParameter, OptionalBitField, OptionalCfgAssembler,
    OptionalCopyAssignBaseAnnotationParameter, OptionalCopyAssignBaseBitField, OptionalCopyAssignBaseCfgAssembler,
    OptionalCopyAssignBaseFalse, OptionalCopyAssignBaseImplicitParameters, OptionalCopyAssignBaseIncludeGuardScope,
    OptionalCopyAssignBaseLocationReference, OptionalCopyAssignBaseNameAndType, OptionalCopyAssignBaseParseResult,
    OptionalCopyAssignBaseSourceFileMap, OptionalCopyAssignBaseStringBasicString, OptionalCopyAssignBaseTorqueMessage,
    OptionalCopyAssignBaseTypeConstraint, OptionalCopyAssignBaseTypeExpression, OptionalCopyAssignBaseTypeVector,
    OptionalCopyAssignBaseUsizeTuple, OptionalCopyAssignBaseVisitResult, OptionalCopyBaseDefinitionLocation,
    OptionalCopyBaseFalse, OptionalCopyBaseFnFunction_19, OptionalCopyBaseGenericType, OptionalCopyBaseLocalLabel,
    OptionalCopyBaseStringStack, OptionalCopyBaseType, OptionalCopyBaseTypeConstraint, OptionalCopyBaseTypeExpression,
    OptionalDestructBaseTrue, OptionalImplicitParameters, OptionalIncludeGuardScope, OptionalLocationReference,
    OptionalMoveAssignBaseAnnotationParameter, OptionalMoveAssignBaseBitField, OptionalMoveAssignBaseCfgAssembler,
    OptionalMoveAssignBaseFalse, OptionalMoveAssignBaseImplicitParameters, OptionalMoveAssignBaseIncludeGuardScope,
    OptionalMoveAssignBaseLocationReference, OptionalMoveAssignBaseNameAndType, OptionalMoveAssignBaseParseResult,
    OptionalMoveAssignBaseSourceFileMap, OptionalMoveAssignBaseStringBasicString, OptionalMoveAssignBaseTorqueMessage,
    OptionalMoveAssignBaseTypeConstraint, OptionalMoveAssignBaseTypeExpression, OptionalMoveAssignBaseTypeVector,
    OptionalMoveAssignBaseUsizeTuple, OptionalMoveAssignBaseVisitResult, OptionalMoveBaseDefinitionLocation,
    OptionalMoveBaseFnFunction_19, OptionalMoveBaseGenericType, OptionalMoveBaseI32Pair, OptionalMoveBaseLocalLabel,
    OptionalMoveBaseStringStack, OptionalMoveBaseTrue, OptionalMoveBaseTypeConstraint, OptionalMoveBaseTypeExpression,
    OptionalMoveBaseTypePtr, OptionalParseResult, OptionalSourceFileMap, OptionalStorageBaseDefinitionLocation,
    OptionalStorageBaseFnFunction_19, OptionalStorageBaseGenericType, OptionalStorageBaseI32Pair,
    OptionalStorageBaseLocalLabel, OptionalStorageBaseStringStack, OptionalStorageBaseTypeConstraint,
    OptionalStorageBaseTypeExpression, OptionalStorageBaseTypePtr, OptionalStringBasicString, OptionalTorqueMessage,
    OptionalTypeConstraint, OptionalTypeExpression, OptionalTypeVector, OptionalUsizeTuple, OptionalVisitResult,
    __optional_copy_assign_base, __optional_copy_base, __optional_destruct_base, __optional_move_assign_base,
    __optional_move_base, __optional_storage_base, __throw_bad_optional_access, optional, optional_2, optional_3,
};
use crate::lib::string::{eq, string};
use crate::lib::utility::{IN_PLACE, in_place_t, pair};
use crate::lib::vector::{TypeVector, vector};
use crate::src::torque::ast::{AnnotationParameter, ClassFieldIndexInfo, ImplicitParameters, TypeExpression};
use crate::src::torque::cfg::CfgAssembler;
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
use rt::{Place as _, Ptr, Text as _};

// [optional.relops] Relational operators

#[inline]
pub unsafe fn eq_type(__x: Ptr<optional_2<Ptr<Type>>>, __y: Ptr<optional_2<Ptr<Type>>>) -> bool {
    if __x.to_bool() != __y.to_bool() {
        return false;
    }
    if !__x.to_bool() {
        return true;
    }
    *(*__x).deref() == *(*__y).deref()
}

#[inline]
pub unsafe fn eq_string(__x: Ptr<OptionalStringBasicString>, __y: Ptr<OptionalStringBasicString>) -> bool {
    if __x.to_bool() != __y.to_bool() {
        return false;
    }
    if !__x.to_bool() {
        return true;
    }
    eq((*__x).deref(), (*__y).deref())
}

#[inline]
pub unsafe fn eq_stack_range(__x: Ptr<optional_3<StackRange>>, __y: Ptr<optional_3<StackRange>>) -> bool {
    if __x.to_bool_2() != __y.to_bool_2() {
        return false;
    }
    if !__x.to_bool_2() {
        return true;
    }
    (*(*__x).deref_2()).eq(*(*__y).deref_2())
}

#[inline]
pub unsafe fn ne(__x: Ptr<optional_2<Ptr<Type>>>, __y: Ptr<optional_2<Ptr<Type>>>) -> bool {
    if __x.to_bool() != __y.to_bool() {
        return true;
    }
    if !__x.to_bool() {
        return false;
    }
    *(*__x).deref() != *(*__y).deref()
}

#[inline]
pub unsafe fn ne_struct_type(__x: Ptr<optional_2<Ptr<StructType>>>, __v: Ptr<Ptr<Type>>) -> bool {
    if __x.has_value() {
        return (*(*__x).deref()).cast() != *__v;
    }
    true
}

impl __optional_destruct_base<TupleUsizeString> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }
}

impl __optional_destruct_base<AnnotationParameter> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }
}

impl __optional_destruct_base<Binding<LocalLabel>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_local_label(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<BitField> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_bit_field(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<CfgAssembler> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_cfg_assembler(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<ImplicitParameters> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }
}

impl __optional_destruct_base<LocationReference> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<LocationReference>) {
        self.__val.construct_copy(__args);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_location_reference(&self, p1: in_place_t, __args: Ptr<LocationReference>) {
        self.__val.construct_move(__args);
        self.m().__engaged = true;
    }
}

impl __optional_destruct_base<NameAndType> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }
}

impl __optional_destruct_base<ParseResult> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }
}

impl __optional_destruct_base<SourceFileMap> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }
}

impl __optional_destruct_base<SpecializationKey<GenericType>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }
}

impl __optional_destruct_base<TorqueMessage> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }
}

impl __optional_destruct_base<VisitResult> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_visit_result(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<IncludeGuardScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_include_guard_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<function<*mut LocationReference>> {
    #[inline]
    pub unsafe fn with_in_place_t_fn(p1: in_place_t, __args: Ptr<function<*mut LocationReference>>) -> Self {
        Self { __val: function::new_move(__args), __engaged: true }
    }
}

impl __optional_destruct_base<TypeVector> {
    #[inline]
    pub unsafe fn reset_type_vector(&self) {
        if self.__engaged {
            self.__val.destroy_3();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<Stack<string>> {
    #[inline]
    pub unsafe fn reset_string(&self) {
        if self.__engaged {
            self.__val.destroy_string();
            self.m().__engaged = false;
        }
    }
}

impl rt::Destroy for __optional_destruct_base<function<*mut LocationReference>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<function<*mut LocationReference>>) {
        __optional_destruct_base::<function<*mut LocationReference>>::destroy(&*this)
    }
}

impl rt::Destroy for __optional_destruct_base<TupleUsizeString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<TupleUsizeString>) {
        __optional_destruct_base::<TupleUsizeString>::destroy(&*this)
    }
}

impl rt::Destroy for __optional_destruct_base<TypeVector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<TypeVector>) {
        __optional_destruct_base::<TypeVector>::destroy(&*this)
    }
}

impl rt::Destroy for __optional_destruct_base<vector<TypeConstraint, allocator<TypeConstraint>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<vector<TypeConstraint, allocator<TypeConstraint>>>) {
        __optional_destruct_base::<vector<TypeConstraint, allocator<TypeConstraint>>>::destroy(&*this)
    }
}

impl rt::Destroy for __optional_destruct_base<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __optional_destruct_base<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>,
    ) {
        __optional_destruct_base::<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>::destroy(&*this)
    }
}

impl rt::Destroy for __optional_destruct_base<AnnotationParameter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<AnnotationParameter>) {
        __optional_destruct_base::<AnnotationParameter>::destroy(&*this)
    }
}

impl rt::Destroy for __optional_destruct_base<Binding<LocalLabel>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<Binding<LocalLabel>>) {
        let _hidden = rt::hide_thrown();
        __optional_destruct_base::<Binding<LocalLabel>>::destroy(&*this)
    }
}

impl rt::Destroy for __optional_destruct_base<BitField> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<BitField>) {
        __optional_destruct_base::<BitField>::destroy(&*this)
    }
}

impl rt::Destroy for __optional_destruct_base<CfgAssembler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<CfgAssembler>) {
        __optional_destruct_base::<CfgAssembler>::destroy(&*this)
    }
}

impl rt::Destroy for __optional_destruct_base<ImplicitParameters> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<ImplicitParameters>) {
        __optional_destruct_base::<ImplicitParameters>::destroy(&*this)
    }
}

impl rt::Destroy for __optional_destruct_base<LocationReference> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<LocationReference>) {
        __optional_destruct_base::<LocationReference>::destroy(&*this)
    }
}

impl rt::Destroy for __optional_destruct_base<NameAndType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<NameAndType>) {
        __optional_destruct_base::<NameAndType>::destroy(&*this)
    }
}

impl rt::Destroy for __optional_destruct_base<ParseResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<ParseResult>) {
        __optional_destruct_base::<ParseResult>::destroy(&*this)
    }
}

impl rt::Destroy for __optional_destruct_base<SourceFileMap> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<SourceFileMap>) {
        __optional_destruct_base::<SourceFileMap>::destroy(&*this)
    }
}

impl rt::Destroy for __optional_destruct_base<SpecializationKey<GenericType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<SpecializationKey<GenericType>>) {
        __optional_destruct_base::<SpecializationKey<GenericType>>::destroy(&*this)
    }
}

impl rt::Destroy for __optional_destruct_base<Stack<Ptr<Type>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<Stack<Ptr<Type>>>) {
        __optional_destruct_base::<Stack<Ptr<Type>>>::destroy(&*this)
    }
}

impl rt::Destroy for __optional_destruct_base<Stack<string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<Stack<string>>) {
        __optional_destruct_base::<Stack<string>>::destroy(&*this)
    }
}

impl rt::Destroy for __optional_destruct_base<Stack<DefinitionLocation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<Stack<DefinitionLocation>>) {
        __optional_destruct_base::<Stack<DefinitionLocation>>::destroy(&*this)
    }
}

impl rt::Destroy for __optional_destruct_base<TorqueMessage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<TorqueMessage>) {
        __optional_destruct_base::<TorqueMessage>::destroy(&*this)
    }
}

impl rt::Destroy for __optional_destruct_base<VisitResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<VisitResult>) {
        __optional_destruct_base::<VisitResult>::destroy(&*this)
    }
}

impl rt::Destroy for __optional_destruct_base<IncludeGuardScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<IncludeGuardScope>) {
        let _hidden = rt::hide_thrown();
        __optional_destruct_base::<IncludeGuardScope>::destroy(&*this)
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

impl OptionalStorageBaseFnFunction_19 {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t_fn(
        p1: in_place_t,
        p2: Ptr<function<*mut LocationReference>>,
    ) -> Self {
        Self {
            base: __optional_destruct_base::<function<*mut LocationReference>>::with_in_place_t_fn(p1, p2),
            _of: PhantomData,
        }
    }
}

impl __optional_storage_base<StorageCategory, OptionalDestructBaseTrue<StorageCategory>> {
    #[inline]
    pub unsafe fn new_storage_category() -> Self {
        Self { base: OptionalDestructBaseTrue::<StorageCategory>::new_storage_category(), _of: PhantomData }
    }
}

impl __optional_storage_base<BuiltinKind, OptionalDestructBaseTrue<BuiltinKind>> {
    #[inline]
    pub unsafe fn new_builtin_kind() -> Self {
        Self { base: OptionalDestructBaseTrue::<BuiltinKind>::new_builtin_kind(), _of: PhantomData }
    }
}

impl __optional_storage_base<ObjectSlotKind, OptionalDestructBaseTrue<ObjectSlotKind>> {
    #[inline]
    pub unsafe fn new_object_slot_kind() -> Self {
        Self { base: OptionalDestructBaseTrue::<ObjectSlotKind>::new_object_slot_kind(), _of: PhantomData }
    }
}

impl OptionalStorageBaseLocalLabel {
    #[inline]
    pub unsafe fn __construct_local_label(
        &self,
        __args: Ptr<BindingsManager<LocalLabel>>,
        __args_2: Ptr<i8>,
        __args_3: Ptr<LocalLabel>,
    ) {
        __construct_at_with_3_args_2::<
            Binding<LocalLabel>,
            Ptr<BindingsManager<LocalLabel>>,
            Ptr<Ptr<i8>>,
            LocalLabel,
            Ptr<BindingsManager<LocalLabel>>,
            Ptr<i8>,
            Ptr<LocalLabel>,
        >(self.__val.p(), __args, __args_2, __args_3);
        self.m().__engaged = true;
    }
}

impl __optional_storage_base<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>> {
    #[inline]
    pub unsafe fn __construct_file(&self, __args: Ptr<File>, __args_2: Ptr<string>) {
        __construct_at_with_2_args_4::<_, Ptr<File>, string, _, _>(self.__val.p(), __args, __args_2);
        self.m().__engaged = true;
    }
}

impl __optional_storage_base<Ptr<Callable>, OptionalDestructBaseTrue<Ptr<Callable>>> {
    #[inline]
    pub unsafe fn __construct_from_callable(&self, __opt: Ptr<optional_2<Ptr<Callable>>>) {
        if __opt.has_value() {
            self.__construct_3::<Ptr<Callable>, _>(*__opt.__get_move());
        }
    }
}

impl OptionalStorageBaseI32Pair {
    #[inline]
    pub unsafe fn __assign_from_i32(
        &self,
        __opt: Ptr<OptionalCopyAssignBaseFalse<pair<i32, i32>, OptionalMoveBaseI32Pair>>,
    ) {
        if self.__engaged == __opt.base.base.base.has_value() {
            if self.__engaged {
                self.__val.assign(Self::__get(&*__opt));
            }
        } else if self.__engaged {
            OptionalDestructBaseTrue::<pair<i32, i32>>::reset(self);
        } else {
            self.__construct_3::<Ptr<pair<i32, i32>>, _>(*Self::__get(&*__opt));
        }
    }
}

impl __optional_storage_base<string, __optional_destruct_base<string>> {
    #[inline]
    pub unsafe fn __assign_from(&self, __opt: Ptr<OptionalCopyAssignBaseStringBasicString>) {
        if self.__engaged == Self::has_value(&*__opt) {
            if self.__engaged {
                self.__val.assign_str_str_2(Self::__get(&*__opt));
            }
        } else if self.__engaged {
            self.reset_2();
        } else {
            self.__construct_4::<Ptr<string>, string>(Self::__get(&*__opt));
        }
    }

    #[inline]
    pub unsafe fn __assign_from_string_optional_move_assign_base(
        &self,
        __opt: Ptr<OptionalMoveAssignBaseStringBasicString>,
    ) {
        if self.__engaged == Self::has_value(&*__opt) {
            if self.__engaged {
                self.__val.assign_move(Self::__get_move(&*__opt));
            }
        } else if self.__engaged {
            self.reset_2();
        } else {
            self.__construct_4::<string, string>(Self::__get_move(&*__opt));
        }
    }
}

impl __optional_storage_base<TypeVector, __optional_destruct_base<TypeVector>> {
    #[inline]
    pub unsafe fn __assign_from(&self, __opt: Ptr<OptionalMoveAssignBaseTypeVector>) {
        if self.__engaged == Self::has_value(&*__opt) {
            if self.__engaged {
                self.__val.assign_move_move_2(Self::__get_move(&*__opt));
            }
        } else if self.__engaged {
            self.reset_type_vector();
        } else {
            self.__construct_4::<TypeVector, TypeVector>(Self::__get_move(&*__opt));
        }
    }
}

impl __optional_storage_base<BitField, __optional_destruct_base<BitField>> {
    #[inline]
    pub unsafe fn __assign_from(&self, __opt: Ptr<OptionalMoveAssignBaseBitField>) {
        if self.__engaged == Self::has_value(&*__opt) {
            if self.__engaged {
                self.__val.assign_move(Self::__get_move(&*__opt));
            }
        } else if self.__engaged {
            self.reset_bit_field();
        } else {
            self.__construct_4::<BitField, BitField>(Self::__get_move(&*__opt));
        }
    }
}

impl OptionalStorageBaseStringStack {
    #[inline]
    pub unsafe fn __assign_from(
        &self,
        __opt: Ptr<OptionalMoveAssignBaseFalse<Stack<string>, OptionalMoveBaseStringStack>>,
    ) {
        if self.__engaged == Self::has_value(&*__opt) {
            if self.__engaged {
                self.__val.assign_move(Self::__get_move(&*__opt));
            }
        } else if self.__engaged {
            __optional_destruct_base::<Stack<string>>::reset_string(self);
        } else {
            self.__construct_4::<Stack<string>, Stack<string>>(Self::__get_move(&*__opt));
        }
    }
}

impl __optional_storage_base<VisitResult, __optional_destruct_base<VisitResult>> {
    #[inline]
    pub unsafe fn __assign_from(&self, __opt: Ptr<OptionalMoveAssignBaseVisitResult>) {
        if self.__engaged == Self::has_value(&*__opt) {
            if self.__engaged {
                self.__val.assign_move(Self::__get_move(&*__opt));
            }
        } else if self.__engaged {
            self.reset_visit_result();
        } else {
            self.__construct_4::<VisitResult, VisitResult>(Self::__get_move(&*__opt));
        }
    }
}

impl rt::Destroy for OptionalStorageBaseFnFunction_19 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseFnFunction_19) {
        OptionalStorageBaseFnFunction_19::destroy::<()>(&*this)
    }
}

impl rt::Destroy for __optional_storage_base<TupleUsizeString, __optional_destruct_base<TupleUsizeString>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __optional_storage_base<TupleUsizeString, __optional_destruct_base<TupleUsizeString>>,
    ) {
        __optional_storage_base::<TupleUsizeString, __optional_destruct_base<TupleUsizeString>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for __optional_storage_base<TypeVector, __optional_destruct_base<TypeVector>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base<TypeVector, __optional_destruct_base<TypeVector>>) {
        __optional_storage_base::<TypeVector, __optional_destruct_base<TypeVector>>::destroy_2(&*this)
    }
}

impl rt::Destroy for OptionalStorageBaseTypeConstraint {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseTypeConstraint) {
        OptionalStorageBaseTypeConstraint::destroy_2(&*this)
    }
}

impl rt::Destroy for OptionalStorageBaseTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseTypeExpression) {
        OptionalStorageBaseTypeExpression::destroy_2(&*this)
    }
}

impl rt::Destroy for __optional_storage_base<AnnotationParameter, __optional_destruct_base<AnnotationParameter>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __optional_storage_base<AnnotationParameter, __optional_destruct_base<AnnotationParameter>>,
    ) {
        __optional_storage_base::<AnnotationParameter, __optional_destruct_base<AnnotationParameter>>::destroy::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for OptionalStorageBaseLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseLocalLabel) {
        let _hidden = rt::hide_thrown();
        OptionalStorageBaseLocalLabel::destroy::<()>(&*this)
    }
}

impl rt::Destroy for __optional_storage_base<BitField, __optional_destruct_base<BitField>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base<BitField, __optional_destruct_base<BitField>>) {
        __optional_storage_base::<BitField, __optional_destruct_base<BitField>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for __optional_storage_base<CfgAssembler, __optional_destruct_base<CfgAssembler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base<CfgAssembler, __optional_destruct_base<CfgAssembler>>) {
        __optional_storage_base::<CfgAssembler, __optional_destruct_base<CfgAssembler>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for __optional_storage_base<ImplicitParameters, __optional_destruct_base<ImplicitParameters>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __optional_storage_base<ImplicitParameters, __optional_destruct_base<ImplicitParameters>>,
    ) {
        __optional_storage_base::<ImplicitParameters, __optional_destruct_base<ImplicitParameters>>::destroy::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for __optional_storage_base<LocationReference, __optional_destruct_base<LocationReference>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __optional_storage_base<LocationReference, __optional_destruct_base<LocationReference>>,
    ) {
        __optional_storage_base::<LocationReference, __optional_destruct_base<LocationReference>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for __optional_storage_base<NameAndType, __optional_destruct_base<NameAndType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base<NameAndType, __optional_destruct_base<NameAndType>>) {
        __optional_storage_base::<NameAndType, __optional_destruct_base<NameAndType>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for __optional_storage_base<ParseResult, __optional_destruct_base<ParseResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base<ParseResult, __optional_destruct_base<ParseResult>>) {
        __optional_storage_base::<ParseResult, __optional_destruct_base<ParseResult>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for __optional_storage_base<SourceFileMap, __optional_destruct_base<SourceFileMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base<SourceFileMap, __optional_destruct_base<SourceFileMap>>) {
        __optional_storage_base::<SourceFileMap, __optional_destruct_base<SourceFileMap>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalStorageBaseGenericType {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseGenericType) {
        OptionalStorageBaseGenericType::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalStorageBaseTypePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseTypePtr) { OptionalStorageBaseTypePtr::destroy::<()>(&*this) }
}

impl rt::Destroy for OptionalStorageBaseStringStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseStringStack) {
        OptionalStorageBaseStringStack::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalStorageBaseDefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseDefinitionLocation) {
        OptionalStorageBaseDefinitionLocation::destroy::<()>(&*this)
    }
}

impl rt::Destroy for __optional_storage_base<TorqueMessage, __optional_destruct_base<TorqueMessage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base<TorqueMessage, __optional_destruct_base<TorqueMessage>>) {
        __optional_storage_base::<TorqueMessage, __optional_destruct_base<TorqueMessage>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for __optional_storage_base<VisitResult, __optional_destruct_base<VisitResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base<VisitResult, __optional_destruct_base<VisitResult>>) {
        __optional_storage_base::<VisitResult, __optional_destruct_base<VisitResult>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for __optional_storage_base<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __optional_storage_base<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>>,
    ) {
        let _hidden = rt::hide_thrown();
        __optional_storage_base::<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>>::destroy::<()>(&*this)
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

impl OptionalCopyBaseFnFunction_19 {
    #[inline]
    pub unsafe fn with_in_place_t_fn(p1: in_place_t, p2: Ptr<function<*mut LocationReference>>) -> Self {
        Self { base: OptionalStorageBaseFnFunction_19::with_in_place_t_and__in_place_t_fn(p1, p2), _of: PhantomData }
    }
}

impl OptionalCopyBaseFalse<LocationReference, __optional_destruct_base<LocationReference>> {
    #[inline]
    pub unsafe fn construct_copy_location_reference(&self, __opt: Ptr<Self>) {
        __optional_storage_base::<LocationReference, __optional_destruct_base<LocationReference>>::construct(self);

        self.__construct_from_optional_copy_base(__opt);
    }
}

impl rt::Destroy for OptionalCopyBaseFnFunction_19 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseFnFunction_19) { OptionalCopyBaseFnFunction_19::destroy::<()>(&*this) }
}

impl rt::Destroy for OptionalCopyBaseFalse<TupleUsizeString, __optional_destruct_base<TupleUsizeString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseFalse<TupleUsizeString, __optional_destruct_base<TupleUsizeString>>) {
        OptionalCopyBaseFalse::<TupleUsizeString, __optional_destruct_base<TupleUsizeString>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyBaseFalse<TypeVector, __optional_destruct_base<TypeVector>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseFalse<TypeVector, __optional_destruct_base<TypeVector>>) {
        OptionalCopyBaseFalse::<TypeVector, __optional_destruct_base<TypeVector>>::destroy_2(&*this)
    }
}

impl rt::Destroy for OptionalCopyBaseTypeConstraint {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseTypeConstraint) { OptionalCopyBaseTypeConstraint::destroy_2(&*this) }
}

impl rt::Destroy for OptionalCopyBaseTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseTypeExpression) { OptionalCopyBaseTypeExpression::destroy_2(&*this) }
}

impl rt::Destroy for OptionalCopyBaseFalse<AnnotationParameter, __optional_destruct_base<AnnotationParameter>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut OptionalCopyBaseFalse<AnnotationParameter, __optional_destruct_base<AnnotationParameter>>,
    ) {
        OptionalCopyBaseFalse::<AnnotationParameter, __optional_destruct_base<AnnotationParameter>>::destroy::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for OptionalCopyBaseLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseLocalLabel) {
        let _hidden = rt::hide_thrown();
        OptionalCopyBaseLocalLabel::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyBaseFalse<BitField, __optional_destruct_base<BitField>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseFalse<BitField, __optional_destruct_base<BitField>>) {
        OptionalCopyBaseFalse::<BitField, __optional_destruct_base<BitField>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyBaseFalse<CfgAssembler, __optional_destruct_base<CfgAssembler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseFalse<CfgAssembler, __optional_destruct_base<CfgAssembler>>) {
        OptionalCopyBaseFalse::<CfgAssembler, __optional_destruct_base<CfgAssembler>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyBaseFalse<ImplicitParameters, __optional_destruct_base<ImplicitParameters>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut OptionalCopyBaseFalse<ImplicitParameters, __optional_destruct_base<ImplicitParameters>>,
    ) {
        OptionalCopyBaseFalse::<ImplicitParameters, __optional_destruct_base<ImplicitParameters>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyBaseFalse<LocationReference, __optional_destruct_base<LocationReference>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut OptionalCopyBaseFalse<LocationReference, __optional_destruct_base<LocationReference>>,
    ) {
        OptionalCopyBaseFalse::<LocationReference, __optional_destruct_base<LocationReference>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyBaseFalse<NameAndType, __optional_destruct_base<NameAndType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseFalse<NameAndType, __optional_destruct_base<NameAndType>>) {
        OptionalCopyBaseFalse::<NameAndType, __optional_destruct_base<NameAndType>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyBaseFalse<ParseResult, __optional_destruct_base<ParseResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseFalse<ParseResult, __optional_destruct_base<ParseResult>>) {
        OptionalCopyBaseFalse::<ParseResult, __optional_destruct_base<ParseResult>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyBaseFalse<SourceFileMap, __optional_destruct_base<SourceFileMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseFalse<SourceFileMap, __optional_destruct_base<SourceFileMap>>) {
        OptionalCopyBaseFalse::<SourceFileMap, __optional_destruct_base<SourceFileMap>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyBaseGenericType {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseGenericType) { OptionalCopyBaseGenericType::destroy::<()>(&*this) }
}

impl rt::Destroy for OptionalCopyBaseType {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseType) { OptionalCopyBaseType::destroy::<()>(&*this) }
}

impl rt::Destroy for OptionalCopyBaseStringStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseStringStack) { OptionalCopyBaseStringStack::destroy::<()>(&*this) }
}

impl rt::Destroy for OptionalCopyBaseDefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseDefinitionLocation) {
        OptionalCopyBaseDefinitionLocation::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyBaseFalse<TorqueMessage, __optional_destruct_base<TorqueMessage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseFalse<TorqueMessage, __optional_destruct_base<TorqueMessage>>) {
        OptionalCopyBaseFalse::<TorqueMessage, __optional_destruct_base<TorqueMessage>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyBaseFalse<VisitResult, __optional_destruct_base<VisitResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseFalse<VisitResult, __optional_destruct_base<VisitResult>>) {
        OptionalCopyBaseFalse::<VisitResult, __optional_destruct_base<VisitResult>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyBaseFalse<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut OptionalCopyBaseFalse<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>>,
    ) {
        let _hidden = rt::hide_thrown();
        OptionalCopyBaseFalse::<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>>::destroy::<()>(&*this)
    }
}

impl OptionalMoveBaseTrue<StorageCategory, __optional_copy_base<StorageCategory>> {
    #[inline]
    pub unsafe fn new_storage_category() -> Self {
        Self { base: __optional_copy_base::<StorageCategory>::new_storage_category(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<BuiltinKind, __optional_copy_base<BuiltinKind>> {
    #[inline]
    pub unsafe fn new_builtin_kind() -> Self {
        Self { base: __optional_copy_base::<BuiltinKind>::new_builtin_kind(), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<ObjectSlotKind, __optional_copy_base<ObjectSlotKind>> {
    #[inline]
    pub unsafe fn new_object_slot_kind() -> Self {
        Self { base: __optional_copy_base::<ObjectSlotKind>::new_object_slot_kind(), _of: PhantomData }
    }
}

impl OptionalMoveBaseFnFunction_19 {
    #[inline]
    pub unsafe fn with_in_place_t_fn(p1: in_place_t, p2: Ptr<function<*mut LocationReference>>) -> Self {
        Self { base: OptionalCopyBaseFnFunction_19::with_in_place_t_fn(p1, p2), _of: PhantomData }
    }
}

impl __optional_move_base<LocationReference, __optional_destruct_base<LocationReference>> {
    #[inline]
    pub unsafe fn construct_copy_location_reference(&self, other: Ptr<Self>) {
        OptionalCopyBaseFalse::<LocationReference, __optional_destruct_base<LocationReference>>::construct_copy_location_reference(self, other.cast());
    }

    #[inline]
    pub unsafe fn construct_move_location_reference(&self, __opt: Ptr<Self>) {
        OptionalCopyBaseFalse::<LocationReference, __optional_destruct_base<LocationReference>>::construct(self);
        self.__construct_from(__opt);
    }
}

impl rt::Destroy for OptionalMoveBaseFnFunction_19 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseFnFunction_19) { OptionalMoveBaseFnFunction_19::destroy::<()>(&*this) }
}

impl rt::Destroy for __optional_move_base<TupleUsizeString, __optional_destruct_base<TupleUsizeString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<TupleUsizeString, __optional_destruct_base<TupleUsizeString>>) {
        __optional_move_base::<TupleUsizeString, __optional_destruct_base<TupleUsizeString>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for __optional_move_base<TypeVector, __optional_destruct_base<TypeVector>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<TypeVector, __optional_destruct_base<TypeVector>>) {
        __optional_move_base::<TypeVector, __optional_destruct_base<TypeVector>>::destroy_2(&*this)
    }
}

impl rt::Destroy for OptionalMoveBaseTypeConstraint {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseTypeConstraint) { OptionalMoveBaseTypeConstraint::destroy_2(&*this) }
}

impl rt::Destroy for OptionalMoveBaseTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseTypeExpression) { OptionalMoveBaseTypeExpression::destroy_2(&*this) }
}

impl rt::Destroy for __optional_move_base<AnnotationParameter, __optional_destruct_base<AnnotationParameter>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __optional_move_base<AnnotationParameter, __optional_destruct_base<AnnotationParameter>>,
    ) {
        __optional_move_base::<AnnotationParameter, __optional_destruct_base<AnnotationParameter>>::destroy::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for OptionalMoveBaseLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseLocalLabel) {
        let _hidden = rt::hide_thrown();
        OptionalMoveBaseLocalLabel::destroy::<()>(&*this)
    }
}

impl rt::Destroy for __optional_move_base<BitField, __optional_destruct_base<BitField>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<BitField, __optional_destruct_base<BitField>>) {
        __optional_move_base::<BitField, __optional_destruct_base<BitField>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for __optional_move_base<CfgAssembler, __optional_destruct_base<CfgAssembler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<CfgAssembler, __optional_destruct_base<CfgAssembler>>) {
        __optional_move_base::<CfgAssembler, __optional_destruct_base<CfgAssembler>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for __optional_move_base<ImplicitParameters, __optional_destruct_base<ImplicitParameters>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __optional_move_base<ImplicitParameters, __optional_destruct_base<ImplicitParameters>>,
    ) {
        __optional_move_base::<ImplicitParameters, __optional_destruct_base<ImplicitParameters>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for __optional_move_base<LocationReference, __optional_destruct_base<LocationReference>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<LocationReference, __optional_destruct_base<LocationReference>>) {
        __optional_move_base::<LocationReference, __optional_destruct_base<LocationReference>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for __optional_move_base<NameAndType, __optional_destruct_base<NameAndType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<NameAndType, __optional_destruct_base<NameAndType>>) {
        __optional_move_base::<NameAndType, __optional_destruct_base<NameAndType>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for __optional_move_base<ParseResult, __optional_destruct_base<ParseResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<ParseResult, __optional_destruct_base<ParseResult>>) {
        __optional_move_base::<ParseResult, __optional_destruct_base<ParseResult>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for __optional_move_base<SourceFileMap, __optional_destruct_base<SourceFileMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<SourceFileMap, __optional_destruct_base<SourceFileMap>>) {
        __optional_move_base::<SourceFileMap, __optional_destruct_base<SourceFileMap>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalMoveBaseGenericType {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseGenericType) { OptionalMoveBaseGenericType::destroy::<()>(&*this) }
}

impl rt::Destroy for OptionalMoveBaseTypePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseTypePtr) { OptionalMoveBaseTypePtr::destroy::<()>(&*this) }
}

impl rt::Destroy for OptionalMoveBaseStringStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseStringStack) { OptionalMoveBaseStringStack::destroy::<()>(&*this) }
}

impl rt::Destroy for OptionalMoveBaseDefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseDefinitionLocation) {
        OptionalMoveBaseDefinitionLocation::destroy::<()>(&*this)
    }
}

impl rt::Destroy for __optional_move_base<TorqueMessage, __optional_destruct_base<TorqueMessage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<TorqueMessage, __optional_destruct_base<TorqueMessage>>) {
        __optional_move_base::<TorqueMessage, __optional_destruct_base<TorqueMessage>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for __optional_move_base<VisitResult, __optional_destruct_base<VisitResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<VisitResult, __optional_destruct_base<VisitResult>>) {
        __optional_move_base::<VisitResult, __optional_destruct_base<VisitResult>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for __optional_move_base<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>>) {
        let _hidden = rt::hide_thrown();
        __optional_move_base::<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>>::destroy::<()>(&*this)
    }
}

impl __optional_copy_assign_base<StorageCategory> {
    #[inline]
    pub unsafe fn new_storage_category() -> Self {
        Self {
            base: OptionalMoveBaseTrue::<StorageCategory, __optional_copy_base<StorageCategory>>::new_storage_category(
            ),
        }
    }
}

impl __optional_copy_assign_base<BuiltinKind> {
    #[inline]
    pub unsafe fn new_builtin_kind() -> Self {
        Self { base: OptionalMoveBaseTrue::<BuiltinKind, __optional_copy_base<BuiltinKind>>::new_builtin_kind() }
    }
}

impl __optional_copy_assign_base<ObjectSlotKind> {
    #[inline]
    pub unsafe fn new_object_slot_kind() -> Self {
        Self {
            base: OptionalMoveBaseTrue::<ObjectSlotKind, __optional_copy_base<ObjectSlotKind>>::new_object_slot_kind(),
        }
    }
}

impl OptionalCopyAssignBaseFalse<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19> {
    #[inline]
    pub unsafe fn with_in_place_t_fn(p1: in_place_t, p2: Ptr<function<*mut LocationReference>>) -> Self {
        Self { base: OptionalMoveBaseFnFunction_19::with_in_place_t_fn(p1, p2), _of: PhantomData }
    }
}

impl OptionalCopyAssignBaseLocationReference {
    #[inline]
    pub unsafe fn construct_copy_location_reference(&self, other: Ptr<Self>) {
        __optional_move_base::<LocationReference, __optional_destruct_base<LocationReference>>::construct_copy_location_reference(self, other.cast());
    }

    #[inline]
    pub unsafe fn construct_move_location_reference(&self, other: Ptr<Self>) {
        __optional_move_base::<LocationReference, __optional_destruct_base<LocationReference>>::construct_move_location_reference(self, other.cast());
    }
}

impl OptionalCopyAssignBaseFalse<pair<i32, i32>, OptionalMoveBaseI32Pair> {
    #[inline]
    pub unsafe fn assign_i32(&self, __opt: Ptr<Self>) -> Ptr<Self> {
        OptionalStorageBaseI32Pair::__assign_from_i32(self, __opt);
        self.p()
    }
}

impl OptionalCopyAssignBaseStringBasicString {
    #[inline]
    pub unsafe fn assign_string(&self, __opt: Ptr<Self>) -> Ptr<Self> {
        __optional_storage_base::<string, __optional_destruct_base<string>>::__assign_from(self, __opt);
        self.p()
    }
}

impl rt::Destroy for OptionalCopyAssignBaseFalse<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut OptionalCopyAssignBaseFalse<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19>,
    ) {
        OptionalCopyAssignBaseFalse::<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19>::destroy::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for OptionalCopyAssignBaseUsizeTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseUsizeTuple) {
        OptionalCopyAssignBaseUsizeTuple::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseTypeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseTypeVector) {
        OptionalCopyAssignBaseTypeVector::destroy_2(&*this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseTypeConstraint {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseTypeConstraint) {
        OptionalCopyAssignBaseTypeConstraint::destroy_2(&*this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseTypeExpression) {
        OptionalCopyAssignBaseTypeExpression::destroy_2(&*this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseAnnotationParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseAnnotationParameter) {
        OptionalCopyAssignBaseAnnotationParameter::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseFalse<Binding<LocalLabel>, OptionalMoveBaseLocalLabel> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseFalse<Binding<LocalLabel>, OptionalMoveBaseLocalLabel>) {
        let _hidden = rt::hide_thrown();
        OptionalCopyAssignBaseFalse::<Binding<LocalLabel>, OptionalMoveBaseLocalLabel>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseBitField {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseBitField) {
        OptionalCopyAssignBaseBitField::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseCfgAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseCfgAssembler) {
        OptionalCopyAssignBaseCfgAssembler::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseImplicitParameters {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseImplicitParameters) {
        OptionalCopyAssignBaseImplicitParameters::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseLocationReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseLocationReference) {
        OptionalCopyAssignBaseLocationReference::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseNameAndType {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseNameAndType) {
        OptionalCopyAssignBaseNameAndType::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseParseResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseParseResult) {
        OptionalCopyAssignBaseParseResult::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseSourceFileMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseSourceFileMap) {
        OptionalCopyAssignBaseSourceFileMap::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseFalse<SpecializationKey<GenericType>, OptionalMoveBaseGenericType> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut OptionalCopyAssignBaseFalse<SpecializationKey<GenericType>, OptionalMoveBaseGenericType>,
    ) {
        OptionalCopyAssignBaseFalse::<SpecializationKey<GenericType>, OptionalMoveBaseGenericType>::destroy::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for OptionalCopyAssignBaseFalse<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseFalse<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>) {
        OptionalCopyAssignBaseFalse::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseFalse<Stack<string>, OptionalMoveBaseStringStack> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseFalse<Stack<string>, OptionalMoveBaseStringStack>) {
        OptionalCopyAssignBaseFalse::<Stack<string>, OptionalMoveBaseStringStack>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseFalse<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut OptionalCopyAssignBaseFalse<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation>,
    ) {
        OptionalCopyAssignBaseFalse::<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation>::destroy::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for OptionalCopyAssignBaseTorqueMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseTorqueMessage) {
        OptionalCopyAssignBaseTorqueMessage::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseVisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseVisitResult) {
        OptionalCopyAssignBaseVisitResult::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalCopyAssignBaseIncludeGuardScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseIncludeGuardScope) {
        let _hidden = rt::hide_thrown();
        OptionalCopyAssignBaseIncludeGuardScope::destroy::<()>(&*this)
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

impl OptionalMoveAssignBaseFalse<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19> {
    #[inline]
    pub unsafe fn with_in_place_t_fn(p1: in_place_t, p2: Ptr<function<*mut LocationReference>>) -> Self {
        Self { base: OptionalCopyAssignBaseFalse::<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19>::with_in_place_t_fn(p1, p2), _of: PhantomData }
    }
}

impl OptionalMoveAssignBaseLocationReference {
    #[inline]
    pub unsafe fn construct_copy_location_reference(&self, __opt: Ptr<Self>) {
        OptionalCopyAssignBaseLocationReference::construct_copy_location_reference(self, __opt.cast());
    }

    #[inline]
    pub unsafe fn construct_move_location_reference(&self, other: Ptr<Self>) {
        OptionalCopyAssignBaseLocationReference::construct_move_location_reference(self, other.cast());
    }
}

impl rt::Destroy for OptionalMoveAssignBaseFalse<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut OptionalMoveAssignBaseFalse<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19>,
    ) {
        OptionalMoveAssignBaseFalse::<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19>::destroy::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for OptionalMoveAssignBaseStringBasicString {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseStringBasicString) {
        OptionalMoveAssignBaseStringBasicString::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseUsizeTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseUsizeTuple) {
        OptionalMoveAssignBaseUsizeTuple::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseTypeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseTypeVector) {
        OptionalMoveAssignBaseTypeVector::destroy_2(&*this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseTypeConstraint {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseTypeConstraint) {
        OptionalMoveAssignBaseTypeConstraint::destroy_2(&*this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseTypeExpression) {
        OptionalMoveAssignBaseTypeExpression::destroy_2(&*this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseAnnotationParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseAnnotationParameter) {
        OptionalMoveAssignBaseAnnotationParameter::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseFalse<Binding<LocalLabel>, OptionalMoveBaseLocalLabel> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseFalse<Binding<LocalLabel>, OptionalMoveBaseLocalLabel>) {
        let _hidden = rt::hide_thrown();
        OptionalMoveAssignBaseFalse::<Binding<LocalLabel>, OptionalMoveBaseLocalLabel>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseBitField {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseBitField) {
        OptionalMoveAssignBaseBitField::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseCfgAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseCfgAssembler) {
        OptionalMoveAssignBaseCfgAssembler::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseImplicitParameters {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseImplicitParameters) {
        OptionalMoveAssignBaseImplicitParameters::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseLocationReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseLocationReference) {
        OptionalMoveAssignBaseLocationReference::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseNameAndType {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseNameAndType) {
        OptionalMoveAssignBaseNameAndType::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseParseResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseParseResult) {
        OptionalMoveAssignBaseParseResult::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseSourceFileMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseSourceFileMap) {
        OptionalMoveAssignBaseSourceFileMap::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseFalse<SpecializationKey<GenericType>, OptionalMoveBaseGenericType> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut OptionalMoveAssignBaseFalse<SpecializationKey<GenericType>, OptionalMoveBaseGenericType>,
    ) {
        OptionalMoveAssignBaseFalse::<SpecializationKey<GenericType>, OptionalMoveBaseGenericType>::destroy::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for OptionalMoveAssignBaseFalse<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseFalse<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>) {
        OptionalMoveAssignBaseFalse::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseFalse<Stack<string>, OptionalMoveBaseStringStack> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseFalse<Stack<string>, OptionalMoveBaseStringStack>) {
        OptionalMoveAssignBaseFalse::<Stack<string>, OptionalMoveBaseStringStack>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseFalse<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut OptionalMoveAssignBaseFalse<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation>,
    ) {
        OptionalMoveAssignBaseFalse::<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation>::destroy::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for OptionalMoveAssignBaseTorqueMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseTorqueMessage) {
        OptionalMoveAssignBaseTorqueMessage::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseVisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseVisitResult) {
        OptionalMoveAssignBaseVisitResult::destroy::<()>(&*this)
    }
}

impl rt::Destroy for OptionalMoveAssignBaseIncludeGuardScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignBaseIncludeGuardScope) {
        let _hidden = rt::hide_thrown();
        OptionalMoveAssignBaseIncludeGuardScope::destroy::<()>(&*this)
    }
}

impl OptionalLocationReference {
    #[inline]
    pub unsafe fn construct_copy_location_reference(&self, other: Ptr<Self>) {
        self.p().cast::<OptionalMoveAssignBaseLocationReference>().construct_copy_location_reference(other.cast());
    }

    #[inline]
    pub unsafe fn construct_move_location_reference(&self, other: Ptr<Self>) {
        self.p().cast::<OptionalMoveAssignBaseLocationReference>().construct_move_location_reference(other.cast());
    }

    /// LWG2756
    #[inline]
    pub unsafe fn assign_value(&self, __v: Ptr<LocationReference>) -> Ptr<Self> {
        if self
            .p()
            .cast::<__optional_storage_base<LocationReference, __optional_destruct_base<LocationReference>>>()
            .has_value()
        {
            self.p()
                .cast::<__optional_storage_base<LocationReference, __optional_destruct_base<LocationReference>>>()
                .__get_mut()
                .assign_move(__v);
        } else {
            self.p()
                .cast::<__optional_storage_base<LocationReference, __optional_destruct_base<LocationReference>>>()
                .__construct_4::<LocationReference, _>(__v);
        }
        self.p()
    }
}

impl optional<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19> {
    #[inline]
    pub unsafe fn from_value_fn(__v: Ptr<function<*mut LocationReference>>) -> Self {
        Self { base: OptionalMoveAssignBaseFalse::<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19>::with_in_place_t_fn(IN_PLACE, __v), _of: PhantomData }
    }
}

impl OptionalStringBasicString {
    #[inline]
    pub unsafe fn assign_value_string(&self, __v: Ptr<string>) -> Ptr<Self> {
        if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&self.base) {
            __optional_storage_base::<string, __optional_destruct_base<string>>::__get_mut(&self.base)
                .assign_str_str_2(__v);
        } else {
            __optional_storage_base::<string, __optional_destruct_base<string>>::__construct_4::<Ptr<string>, string>(
                &self.base, __v,
            );
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_value_string_basic_string(&self, __v: Ptr<string>) -> Ptr<Self> {
        if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&self.base) {
            __optional_storage_base::<string, __optional_destruct_base<string>>::__get_mut(&self.base).assign_move(__v);
        } else {
            __optional_storage_base::<string, __optional_destruct_base<string>>::__construct_4::<string, string>(
                &self.base, __v,
            );
        }
        self.p()
    }

    #[inline]
    pub unsafe fn value_mut_string(&self) -> Ptr<string> {
        if !__optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&self.base) {
            __throw_bad_optional_access();
        }
        __optional_storage_base::<string, __optional_destruct_base<string>>::__get_mut(&self.base)
    }
}

impl OptionalTypeVector {
    #[inline]
    pub unsafe fn assign_value(&self, __v: Ptr<TypeVector>) -> Ptr<Self> {
        if __optional_storage_base::<TypeVector, __optional_destruct_base<TypeVector>>::has_value(&self.base) {
            __optional_storage_base::<TypeVector, __optional_destruct_base<TypeVector>>::__get_mut(&self.base)
                .assign_value_2(__v);
        } else {
            __optional_storage_base::<TypeVector, __optional_destruct_base<TypeVector>>::__construct_4::<
                Ptr<TypeVector>,
                TypeVector,
            >(&self.base, __v);
        }
        self.p()
    }
}

impl OptionalTypeConstraint {
    #[inline]
    pub unsafe fn assign_value(&self, __v: Ptr<vector<TypeConstraint, allocator<TypeConstraint>>>) -> Ptr<Self> {
        if OptionalStorageBaseTypeConstraint::has_value(&self.base) {
            OptionalStorageBaseTypeConstraint::__get_mut(&self.base).assign_move_move_2(__v);
        } else {
            OptionalStorageBaseTypeConstraint::__construct_4::<
                vector<TypeConstraint, allocator<TypeConstraint>>,
                vector<TypeConstraint, allocator<TypeConstraint>>,
            >(&self.base, __v);
        }
        self.p()
    }
}

impl OptionalBitField {
    #[inline]
    pub unsafe fn assign_value(&self, __v: Ptr<BitField>) -> Ptr<Self> {
        if self.p().cast::<__optional_storage_base<BitField, __optional_destruct_base<BitField>>>().has_value() {
            self.p()
                .cast::<__optional_storage_base<BitField, __optional_destruct_base<BitField>>>()
                .__get_mut()
                .assign_move(__v);
        } else {
            self.p()
                .cast::<__optional_storage_base<BitField, __optional_destruct_base<BitField>>>()
                .__construct_4::<BitField, _>(__v);
        }
        self.p()
    }
}

impl OptionalCfgAssembler {
    #[inline]
    pub unsafe fn assign_value(&self, __v: Ptr<CfgAssembler>) -> Ptr<Self> {
        if self.p().cast::<__optional_storage_base<CfgAssembler, __optional_destruct_base<CfgAssembler>>>().has_value()
        {
            self.p()
                .cast::<__optional_storage_base<CfgAssembler, __optional_destruct_base<CfgAssembler>>>()
                .__get_mut()
                .assign_move(__v);
        } else {
            self.p()
                .cast::<__optional_storage_base<CfgAssembler, __optional_destruct_base<CfgAssembler>>>()
                .__construct_4::<CfgAssembler, _>(__v);
        }
        self.p()
    }
}

impl optional_3<ClassFieldIndexInfo> {
    #[inline]
    pub unsafe fn assign_value_class_field_index_info(&self, __v: ClassFieldIndexInfo) -> Ptr<Self> {
        if self.base.has_value_2() {
            *self.base.__get_mut().m() = __v;
        } else {
            self.base.__construct_3::<ClassFieldIndexInfo, ClassFieldIndexInfo>(__v);
        }
        self.p()
    }
}

impl OptionalSourceFileMap {
    #[inline]
    pub unsafe fn assign_value(&self, __v: Ptr<SourceFileMap>) -> Ptr<Self> {
        if __optional_storage_base::<SourceFileMap, __optional_destruct_base<SourceFileMap>>::has_value(&self.base) {
            __optional_storage_base::<SourceFileMap, __optional_destruct_base<SourceFileMap>>::__get_mut(&self.base)
                .assign(__v);
        } else {
            __optional_storage_base::<SourceFileMap, __optional_destruct_base<SourceFileMap>>::__construct_4::<
                Ptr<SourceFileMap>,
                SourceFileMap,
            >(&self.base, __v);
        }
        self.p()
    }
}

impl optional_3<SourcePosition> {
    #[inline]
    pub unsafe fn assign_value_source_position(&self, __v: Ptr<SourcePosition>) -> Ptr<Self> {
        if self.base.has_value_2() {
            *self.base.__get_mut().m() = *__v;
        } else {
            self.base.__construct_3::<Ptr<SourcePosition>, Ptr<SourcePosition>>(__v);
        }
        self.p()
    }
}

impl optional<Stack<string>, OptionalMoveBaseStringStack> {
    #[inline]
    pub unsafe fn assign_value_string_stack(&self, __v: Ptr<Stack<string>>) -> Ptr<Self> {
        if OptionalStorageBaseStringStack::has_value(&self.base) {
            OptionalStorageBaseStringStack::__get_mut(&self.base).assign_move(__v);
        } else {
            OptionalStorageBaseStringStack::__construct_4::<Stack<string>, Stack<string>>(&self.base, __v);
        }
        self.p()
    }
}

impl OptionalTorqueMessage {
    #[inline]
    pub unsafe fn assign_value(&self, __v: Ptr<TorqueMessage>) -> Ptr<Self> {
        if self
            .p()
            .cast::<__optional_storage_base<TorqueMessage, __optional_destruct_base<TorqueMessage>>>()
            .has_value()
        {
            self.p()
                .cast::<__optional_storage_base<TorqueMessage, __optional_destruct_base<TorqueMessage>>>()
                .__get_mut()
                .assign(__v);
        } else {
            self.p()
                .cast::<__optional_storage_base<TorqueMessage, __optional_destruct_base<TorqueMessage>>>()
                .__construct_4::<Ptr<TorqueMessage>, _>(__v);
        }
        self.p()
    }
}

impl OptionalVisitResult {
    #[inline]
    pub unsafe fn assign_value(&self, __v: Ptr<VisitResult>) -> Ptr<Self> {
        if self.p().cast::<__optional_storage_base<VisitResult, __optional_destruct_base<VisitResult>>>().has_value() {
            self.p()
                .cast::<__optional_storage_base<VisitResult, __optional_destruct_base<VisitResult>>>()
                .__get_mut()
                .assign(__v);
        } else {
            self.p()
                .cast::<__optional_storage_base<VisitResult, __optional_destruct_base<VisitResult>>>()
                .__construct_4::<Ptr<VisitResult>, _>(__v);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_value_visit_result(&self, __v: Ptr<VisitResult>) -> Ptr<Self> {
        if self.p().cast::<__optional_storage_base<VisitResult, __optional_destruct_base<VisitResult>>>().has_value() {
            self.p()
                .cast::<__optional_storage_base<VisitResult, __optional_destruct_base<VisitResult>>>()
                .__get_mut()
                .assign_move(__v);
        } else {
            self.p()
                .cast::<__optional_storage_base<VisitResult, __optional_destruct_base<VisitResult>>>()
                .__construct_4::<VisitResult, _>(__v);
        }
        self.p()
    }
}

impl optional<Binding<LocalLabel>, OptionalMoveBaseLocalLabel> {
    #[inline]
    pub unsafe fn emplace(
        &self,
        __args: Ptr<Ptr<BindingsManager<LocalLabel>>>,
        __args_2: Ptr<Ptr<i8>>,
        __args_3: Ptr<LocalLabel>,
    ) -> Ptr<Binding<LocalLabel>> {
        self.p().cast::<__optional_destruct_base<Binding<LocalLabel>>>().reset_local_label();
        self.p().cast::<OptionalStorageBaseLocalLabel>().__construct_local_label(*__args, *__args_2, __args_3);
        self.p().cast::<OptionalStorageBaseLocalLabel>().__get_mut()
    }
}

impl OptionalIncludeGuardScope {
    #[inline]
    pub unsafe fn emplace(&self, __args: Ptr<Ptr<File>>, __args_2: Ptr<string>) -> Ptr<IncludeGuardScope> {
        __optional_destruct_base::<IncludeGuardScope>::reset_include_guard_scope(&self.base);
        __optional_storage_base::<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>>::__construct_file(
            &self.base, *__args, __args_2,
        );
        __optional_storage_base::<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>>::__get_mut(&self.base)
    }
}

impl MaybeSpecializationKey {
    #[inline]
    pub unsafe fn value_generic_type(&self) -> Ptr<SpecializationKey<GenericType>> {
        if !OptionalStorageBaseGenericType::has_value(&self.base) {
            __throw_bad_optional_access();
        }
        OptionalStorageBaseGenericType::__get(&self.base)
    }
}

impl optional_2<Ptr<AggregateType>> {
    #[inline]
    pub unsafe fn value_or_move_ptrrtcvoid(&self, __v: Ptr<Ptr<rt::c_void>>) -> Ptr<AggregateType> {
        if self.has_value() { *self.__get_mut() } else { Ptr::null() }
    }
}

impl rt::Destroy for optional<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19>) {
        optional::<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19>::destroy(&*this)
    }
}

impl rt::Destroy for OptionalUsizeTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalUsizeTuple) { OptionalUsizeTuple::destroy(&*this) }
}

impl rt::Destroy for OptionalTypeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTypeVector) { OptionalTypeVector::destroy_3(&*this) }
}

impl rt::Destroy for OptionalTypeConstraint {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTypeConstraint) { OptionalTypeConstraint::destroy_3(&*this) }
}

impl rt::Destroy for OptionalTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTypeExpression) { OptionalTypeExpression::destroy_3(&*this) }
}

impl rt::Destroy for OptionalAnnotationParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAnnotationParameter) { OptionalAnnotationParameter::destroy(&*this) }
}

impl rt::Destroy for optional<Binding<LocalLabel>, OptionalMoveBaseLocalLabel> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<Binding<LocalLabel>, OptionalMoveBaseLocalLabel>) {
        let _hidden = rt::hide_thrown();
        optional::<Binding<LocalLabel>, OptionalMoveBaseLocalLabel>::destroy(&*this)
    }
}

impl rt::Destroy for OptionalBitField {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalBitField) { OptionalBitField::destroy(&*this) }
}

rt::leads!(OptionalBitField => BitField, |this| this.arrow_2());

impl rt::Destroy for OptionalCfgAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCfgAssembler) { OptionalCfgAssembler::destroy(&*this) }
}

impl rt::Destroy for OptionalImplicitParameters {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalImplicitParameters) { OptionalImplicitParameters::destroy(&*this) }
}

impl rt::Destroy for OptionalLocationReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalLocationReference) { OptionalLocationReference::destroy(&*this) }
}

impl rt::Destroy for OptionalParseResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalParseResult) { OptionalParseResult::destroy(&*this) }
}

impl rt::Destroy for OptionalSourceFileMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalSourceFileMap) { OptionalSourceFileMap::destroy(&*this) }
}

impl rt::Destroy for MaybeSpecializationKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaybeSpecializationKey) { MaybeSpecializationKey::destroy(&*this) }
}

rt::leads!(MaybeSpecializationKey => SpecializationKey<GenericType>, |this| this.arrow());

impl rt::Destroy for optional<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>) {
        optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::destroy(&*this)
    }
}

impl rt::Destroy for optional<Stack<string>, OptionalMoveBaseStringStack> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<Stack<string>, OptionalMoveBaseStringStack>) {
        optional::<Stack<string>, OptionalMoveBaseStringStack>::destroy(&*this)
    }
}

impl rt::Destroy for optional<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation>) {
        optional::<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation>::destroy(&*this)
    }
}

impl rt::Destroy for OptionalTorqueMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTorqueMessage) { OptionalTorqueMessage::destroy(&*this) }
}

impl rt::Destroy for OptionalVisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalVisitResult) { OptionalVisitResult::destroy(&*this) }
}

impl rt::Destroy for OptionalIncludeGuardScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalIncludeGuardScope) {
        let _hidden = rt::hide_thrown();
        OptionalIncludeGuardScope::destroy(&*this)
    }
}
