//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/erase.h, third_party/libc++/src/include/__vector/vector.h, third_party/libc++/src/include/__vector/vector_bool.h

use std::marker::PhantomData;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::copies::lib::algorithm::remove_if_variable;
use crate::experimental::redline::core_::builder::{BuilderSlot, KnownKey, MemberSlot, PrivateName, Variable};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{ArgSpec, BuiltinFunction, BuiltinGlobal, NativeFunction, OptionKey};
use crate::experimental::redline::core_::selection::ParamSpec;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::engine::amplifier::AmplifyStrategyInfo;
use crate::experimental::redline::fast::ast::{Expression, Node, Statement, SwitchCase, VariableDeclarator};
use crate::experimental::redline::fast::scope::Binding;
use crate::experimental::redline::generators::api_generators::{ApiGenerator, HostObject, Param};
use crate::experimental::redline::generators::codegen::BooleanMethodCallCandidate;
use crate::experimental::redline::generators::generator::{GenContext, Generator};
use crate::experimental::redline::generators::generators::{GenReturnOverrideAccessor, GenReturnOverrideReceiver};
use crate::experimental::redline::generators::shapes_generators::ShapesGenerator;
use crate::experimental::redline::generators::values_generators::ViewInfo;
use crate::experimental::redline::minimizer::minimizer::{ExpressionSimplifierSlot, Reducer};
use crate::experimental::redline::mutators::explore::ExploreProbe;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::lib::algorithm::{__copy_n_wrap_iter_ptr, __copy_ptr, __unwrap_iter_impl, fill_n};
use crate::lib::bit_reference::__bit_iterator;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, distance, sub_wrap_iter};
use crate::lib::memory::{ProgramPtr, __temp_value, allocator, allocator_traits};
use crate::lib::split_buffer::{SplitBufferUsize, __split_buffer};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::thread::thread;
use crate::lib::utility::pair;
use crate::lib::vector::{
    VectorBuilderSlot, VectorBuiltinGlobal, VectorConstructTransactionAmplifyStrategyInfo,
    VectorConstructTransactionApiGenerator, VectorConstructTransactionArgSpec, VectorConstructTransactionBinding,
    VectorConstructTransactionBuiltinFunction, VectorConstructTransactionBuiltinGlobal,
    VectorConstructTransactionBuiltinType, VectorConstructTransactionCaptureTrigger,
    VectorConstructTransactionComponent, VectorConstructTransactionExpression, VectorConstructTransactionFakeComponent,
    VectorConstructTransactionFileResult, VectorConstructTransactionGenerator, VectorConstructTransactionJsonValue,
    VectorConstructTransactionKnownKey, VectorConstructTransactionMutator, VectorConstructTransactionNativeFunction,
    VectorConstructTransactionNodeAllocator, VectorConstructTransactionOptionKey, VectorConstructTransactionParam,
    VectorConstructTransactionParamSpec, VectorConstructTransactionPrivateName, VectorConstructTransactionProgramPtr,
    VectorConstructTransactionRule, VectorConstructTransactionScope, VectorConstructTransactionShapesGenerator,
    VectorConstructTransactionStatement, VectorConstructTransactionStringPairJsonValue,
    VectorConstructTransactionStringViewPairI32, VectorConstructTransactionStringViewPairStringView,
    VectorConstructTransactionSwitchCase, VectorConstructTransactionTemplateElement, VectorConstructTransactionTunable,
    VectorConstructTransactionU32PairF64, VectorConstructTransactionVariable,
    VectorConstructTransactionVariableDeclarator, VectorReducer, VectorStatement, VectorStatementPtr,
    VectorStringPairF64, VectorStringPairJsonValue, VectorStringViewBool, VectorStringViewExpression,
    VectorStringViewI32, VectorU32PairF64, VectorUsizeVector, __vector_layout, vector,
};
use crate::src::copies::lib::vector::VectorBool;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn erase_if(
    __c: Ptr<vector<Variable, allocator<Variable>>>,
    __pred: impl Fn(Ptr<Variable>) -> bool + Copy,
) -> usize {
    let old_size = __c.size();
    __c.erase_wrap_iter_ptr___wrap_iter_2::<33>(
        __wrap_iter::from_ptr(remove_if_variable(__c.begin_mut(), __c.end_mut(), __pred)),
        __wrap_iter::from_ptr(__c.end_mut()),
    );
    old_size.wrapping_sub(__c.size())
}

impl rt::Destroy for VectorConstructTransactionComponent {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionComponent) {
        VectorConstructTransactionComponent::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTunable {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTunable) {
        VectorConstructTransactionTunable::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionFakeComponent {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFakeComponent) {
        VectorConstructTransactionFakeComponent::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionFileResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFileResult) {
        VectorConstructTransactionFileResult::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionParam {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionParam) { VectorConstructTransactionParam::destroy(&*this) }
}

impl rt::Destroy for VectorConstructTransactionRule {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionRule) { VectorConstructTransactionRule::destroy(&*this) }
}

impl rt::Destroy for VectorConstructTransactionAmplifyStrategyInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionAmplifyStrategyInfo) {
        VectorConstructTransactionAmplifyStrategyInfo::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionApiGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionApiGenerator) {
        VectorConstructTransactionApiGenerator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionArgSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionArgSpec) {
        VectorConstructTransactionArgSpec::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionBuiltinFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBuiltinFunction) {
        VectorConstructTransactionBuiltinFunction::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionBuiltinGlobal {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBuiltinGlobal) {
        VectorConstructTransactionBuiltinGlobal::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionBuiltinType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBuiltinType) {
        VectorConstructTransactionBuiltinType::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionCaptureTrigger {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCaptureTrigger) {
        VectorConstructTransactionCaptureTrigger::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionGenerator) {
        VectorConstructTransactionGenerator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionJsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionJsonValue) {
        VectorConstructTransactionJsonValue::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionKnownKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionKnownKey) {
        VectorConstructTransactionKnownKey::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionMutator) {
        VectorConstructTransactionMutator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionNativeFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionNativeFunction) {
        VectorConstructTransactionNativeFunction::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionOptionKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionOptionKey) {
        VectorConstructTransactionOptionKey::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionParamSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionParamSpec) {
        VectorConstructTransactionParamSpec::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionPrivateName {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPrivateName) {
        VectorConstructTransactionPrivateName::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionShapesGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionShapesGenerator) {
        VectorConstructTransactionShapesGenerator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionVariable {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionVariable) {
        VectorConstructTransactionVariable::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionBinding {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBinding) {
        VectorConstructTransactionBinding::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionExpression) {
        VectorConstructTransactionExpression::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionNodeAllocator) {
        VectorConstructTransactionNodeAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionScope) { VectorConstructTransactionScope::destroy(&*this) }
}

impl rt::Destroy for VectorConstructTransactionStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStatement) {
        VectorConstructTransactionStatement::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionSwitchCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSwitchCase) {
        VectorConstructTransactionSwitchCase::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTemplateElement {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTemplateElement) {
        VectorConstructTransactionTemplateElement::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionVariableDeclarator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionVariableDeclarator) {
        VectorConstructTransactionVariableDeclarator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringPairJsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringPairJsonValue) {
        VectorConstructTransactionStringPairJsonValue::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringViewPairI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringViewPairI32) {
        VectorConstructTransactionStringViewPairI32::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringViewPairStringView {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringViewPairStringView) {
        VectorConstructTransactionStringViewPairStringView::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionU32PairF64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU32PairF64) {
        VectorConstructTransactionU32PairF64::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionProgramPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionProgramPtr) {
        VectorConstructTransactionProgramPtr::destroy(&*this)
    }
}

impl vector<Param, allocator<Param>> {
    #[inline]
    pub unsafe fn from_initializer_list_param(__il: initializer_list<Param>) -> Self {
        let this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        this.__init_with_size_ptr::<17>(__il.begin(), __il.end(), __il.size());
        this
    }
}

impl vector<ArgSpec, allocator<ArgSpec>> {
    #[inline]
    pub unsafe fn from_initializer_list_arg_spec(__il: initializer_list<ArgSpec>) -> Self {
        let this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        this.__init_with_size_ptr::<34>(__il.begin(), __il.end(), __il.size());
        this
    }
}

impl vector<KnownKey, allocator<KnownKey>> {
    #[inline]
    pub unsafe fn from_initializer_list_known_key(__il: initializer_list<KnownKey>) -> Self {
        let this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        this.__init_with_size_ptr::<25>(__il.begin(), __il.end(), __il.size());
        this
    }
}

impl vector<OptionKey, allocator<OptionKey>> {
    #[inline]
    pub unsafe fn from_initializer_list_option_key(__il: initializer_list<OptionKey>) -> Self {
        let this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        this.__init_with_size_ptr::<57>(__il.begin(), __il.end(), __il.size());
        this
    }
}

impl vector<NativeFunction, allocator<NativeFunction>> {
    #[inline]
    pub unsafe fn assign_initializer_list_native_function(&self, __il: initializer_list<NativeFunction>) -> Ptr<Self> {
        self.assign_first_2::<_, 21>(__il.begin(), __il.end());
        self.p()
    }
}

impl vector<string, allocator<string>> {
    #[inline]
    pub unsafe fn assign_first_string_view(
        &self,
        __first: __wrap_iter<Ptr<string_view>>,
        __last: __wrap_iter<Ptr<string_view>>,
    ) {
        self.__assign_with_size_string_view(__first, __last, distance(__first, __last));
    }

    // The `_Iterator` in `*_with_size` functions can be input-only only if called from `*_range` (since C++23).
    // Otherwise, `_Iterator` is a forward iterator.

    #[inline]
    pub unsafe fn __assign_with_size_string_view(
        &self,
        __first: __wrap_iter<Ptr<string_view>>,
        __last: __wrap_iter<Ptr<string_view>>,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= self.capacity() {
            let size = self.size();
            if new_size > size {
                let mid = __copy_n_wrap_iter_ptr(__first, size as isize, self.__layout.__begin_ptr_mut()).__in;
                self.__construct_at_end_first_2(mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_ptr::<_, _, _, __unwrap_iter_impl<__wrap_iter<Ptr<string_view>>>>(
                    __first,
                    __last,
                    self.__layout.__begin_ptr_mut(),
                )
                .__out;
                self.__destruct_at_end_ptr(m);
            }
        } else {
            self.__vdeallocate_2();
            self.__vallocate(self.__recommend(new_size));
            self.__construct_at_end_first_2(__first, __last, new_size);
        }
    }
}

impl rt::Destroy for vector<GenReturnOverrideAccessor, allocator<GenReturnOverrideAccessor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<GenReturnOverrideAccessor, allocator<GenReturnOverrideAccessor>>) {
        vector::<GenReturnOverrideAccessor, allocator<GenReturnOverrideAccessor>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<BooleanMethodCallCandidate, allocator<BooleanMethodCallCandidate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BooleanMethodCallCandidate, allocator<BooleanMethodCallCandidate>>) {
        vector::<BooleanMethodCallCandidate, allocator<BooleanMethodCallCandidate>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<GenReturnOverrideReceiver, allocator<GenReturnOverrideReceiver>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<GenReturnOverrideReceiver, allocator<GenReturnOverrideReceiver>>) {
        vector::<GenReturnOverrideReceiver, allocator<GenReturnOverrideReceiver>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<ViewInfo>, allocator<Ptr<ViewInfo>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<ViewInfo>, allocator<Ptr<ViewInfo>>>) {
        vector::<Ptr<ViewInfo>, allocator<Ptr<ViewInfo>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<BuiltinGlobal>, allocator<Ptr<BuiltinGlobal>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<BuiltinGlobal>, allocator<Ptr<BuiltinGlobal>>>) {
        vector::<Ptr<BuiltinGlobal>, allocator<Ptr<BuiltinGlobal>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Component>, allocator<Ptr<Component>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Component>, allocator<Ptr<Component>>>) {
        vector::<Ptr<Component>, allocator<Ptr<Component>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<KnownKey>, allocator<Ptr<KnownKey>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<KnownKey>, allocator<Ptr<KnownKey>>>) {
        vector::<Ptr<KnownKey>, allocator<Ptr<KnownKey>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<PrivateName>, allocator<Ptr<PrivateName>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<PrivateName>, allocator<Ptr<PrivateName>>>) {
        vector::<Ptr<PrivateName>, allocator<Ptr<PrivateName>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Tunable>, allocator<Ptr<Tunable>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Tunable>, allocator<Ptr<Tunable>>>) {
        vector::<Ptr<Tunable>, allocator<Ptr<Tunable>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Variable>, allocator<Ptr<Variable>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Variable>, allocator<Ptr<Variable>>>) {
        vector::<Ptr<Variable>, allocator<Ptr<Variable>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<ExpressionSimplifierSlot, allocator<ExpressionSimplifierSlot>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ExpressionSimplifierSlot, allocator<ExpressionSimplifierSlot>>) {
        vector::<ExpressionSimplifierSlot, allocator<ExpressionSimplifierSlot>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<FakeComponent>, allocator<Ptr<FakeComponent>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<FakeComponent>, allocator<Ptr<FakeComponent>>>) {
        vector::<Ptr<FakeComponent>, allocator<Ptr<FakeComponent>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<HostObject, allocator<HostObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<HostObject, allocator<HostObject>>) {
        vector::<HostObject, allocator<HostObject>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Param, allocator<Param>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Param, allocator<Param>>) { vector::<Param, allocator<Param>>::destroy(&*this) }
}

impl rt::Destroy for vector<ViewInfo, allocator<ViewInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ViewInfo, allocator<ViewInfo>>) {
        vector::<ViewInfo, allocator<ViewInfo>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<AmplifyStrategyInfo, allocator<AmplifyStrategyInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<AmplifyStrategyInfo, allocator<AmplifyStrategyInfo>>) {
        vector::<AmplifyStrategyInfo, allocator<AmplifyStrategyInfo>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<ApiGenerator, allocator<ApiGenerator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ApiGenerator, allocator<ApiGenerator>>) {
        vector::<ApiGenerator, allocator<ApiGenerator>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<ArgSpec, allocator<ArgSpec>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ArgSpec, allocator<ArgSpec>>) {
        vector::<ArgSpec, allocator<ArgSpec>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<MemberSlot, allocator<MemberSlot>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MemberSlot, allocator<MemberSlot>>) {
        vector::<MemberSlot, allocator<MemberSlot>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<BuilderSlot, allocator<BuilderSlot>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BuilderSlot, allocator<BuilderSlot>>) {
        vector::<BuilderSlot, allocator<BuilderSlot>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<BuiltinFunction, allocator<BuiltinFunction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BuiltinFunction, allocator<BuiltinFunction>>) {
        vector::<BuiltinFunction, allocator<BuiltinFunction>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<ExploreProbe, allocator<ExploreProbe>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ExploreProbe, allocator<ExploreProbe>>) {
        vector::<ExploreProbe, allocator<ExploreProbe>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<GenContext, allocator<GenContext>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<GenContext, allocator<GenContext>>) {
        vector::<GenContext, allocator<GenContext>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Generator>, allocator<Ptr<Generator>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Generator>, allocator<Ptr<Generator>>>) {
        vector::<Ptr<Generator>, allocator<Ptr<Generator>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<KnownKey, allocator<KnownKey>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<KnownKey, allocator<KnownKey>>) {
        vector::<KnownKey, allocator<KnownKey>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Mutator>, allocator<Ptr<Mutator>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Mutator>, allocator<Ptr<Mutator>>>) {
        vector::<Ptr<Mutator>, allocator<Ptr<Mutator>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<OptionKey, allocator<OptionKey>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<OptionKey, allocator<OptionKey>>) {
        vector::<OptionKey, allocator<OptionKey>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<ParamSpec, allocator<ParamSpec>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ParamSpec, allocator<ParamSpec>>) {
        vector::<ParamSpec, allocator<ParamSpec>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<PrivateName, allocator<PrivateName>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PrivateName, allocator<PrivateName>>) {
        vector::<PrivateName, allocator<PrivateName>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Reducer>, allocator<Ptr<Reducer>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Reducer>, allocator<Ptr<Reducer>>>) {
        vector::<Ptr<Reducer>, allocator<Ptr<Reducer>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<ShapesGenerator, allocator<ShapesGenerator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ShapesGenerator, allocator<ShapesGenerator>>) {
        vector::<ShapesGenerator, allocator<ShapesGenerator>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Variable, allocator<Variable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Variable, allocator<Variable>>) {
        vector::<Variable, allocator<Variable>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Binding>, allocator<Ptr<Binding>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Binding>, allocator<Ptr<Binding>>>) {
        vector::<Ptr<Binding>, allocator<Ptr<Binding>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Expression>, allocator<Ptr<Expression>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Expression>, allocator<Ptr<Expression>>>) {
        vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Node>, allocator<Ptr<Node>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Node>, allocator<Ptr<Node>>>) {
        vector::<Ptr<Node>, allocator<Ptr<Node>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Statement>, allocator<Ptr<Statement>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>) {
        vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<SwitchCase>, allocator<Ptr<SwitchCase>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<SwitchCase>, allocator<Ptr<SwitchCase>>>) {
        vector::<Ptr<SwitchCase>, allocator<Ptr<SwitchCase>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<VariableDeclarator>, allocator<Ptr<VariableDeclarator>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<VariableDeclarator>, allocator<Ptr<VariableDeclarator>>>) {
        vector::<Ptr<VariableDeclarator>, allocator<Ptr<VariableDeclarator>>>::destroy(&*this)
    }
}

impl rt::Destroy for VectorBuiltinGlobal {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBuiltinGlobal) { VectorBuiltinGlobal::destroy(&*this) }
}

impl rt::Destroy for VectorBuilderSlot {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBuilderSlot) { VectorBuilderSlot::destroy(&*this) }
}

impl rt::Destroy for VectorStringViewBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringViewBool) { VectorStringViewBool::destroy(&*this) }
}

impl rt::Destroy for VectorStringViewI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringViewI32) { VectorStringViewI32::destroy(&*this) }
}

impl rt::Destroy for VectorStringViewExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringViewExpression) { VectorStringViewExpression::destroy(&*this) }
}

impl rt::Destroy for VectorU32PairF64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU32PairF64) { VectorU32PairF64::destroy(&*this) }
}

impl rt::Destroy for vector<ProgramPtr, allocator<ProgramPtr>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ProgramPtr, allocator<ProgramPtr>>) {
        vector::<ProgramPtr, allocator<ProgramPtr>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<thread, allocator<thread>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<thread, allocator<thread>>) {
        vector::<thread, allocator<thread>>::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorReducer) { VectorReducer::destroy_2(&*this) }
}

impl rt::Destroy for VectorStatementPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStatementPtr) { VectorStatementPtr::destroy(&*this) }
}

impl rt::Destroy for VectorStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStatement) { VectorStatement::destroy_2(&*this) }
}

impl rt::Destroy for VectorUsizeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizeVector) { VectorUsizeVector::destroy_2(&*this) }
}

impl VectorStringPairF64 {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_pair(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<f64>,
    ) -> Ptr<pair<string, f64>> {
        rt::scoped!(
            __split_buffer<pair<string, f64>>,
            v = __split_buffer::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::construct_string_ptr_pair(*self.__layout.__alloc_mut(), end, __args, __args_2);
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_pair(&self, __args: Ptr<string>, __args_2: Ptr<f64>) -> Ptr<pair<string, f64>> {
        if self.size() != self.capacity() {
            allocator_traits::construct_string_ptr_pair(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                __args,
                __args_2,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_string_pair(__args, __args_2);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}

impl VectorStringPairJsonValue {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_pair(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<JsonValue>,
    ) -> Ptr<pair<string, JsonValue>> {
        rt::scoped!(
            __split_buffer<pair<string, JsonValue>>,
            v = __split_buffer::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<pair<string, JsonValue>>>::construct_with_2_args::<_, string, JsonValue, _, _, _>(
            *self.__layout.__alloc_mut(),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_pair(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<JsonValue>,
    ) -> Ptr<pair<string, JsonValue>> {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<pair<string, JsonValue>>>::construct_with_2_args::<
                _,
                string,
                JsonValue,
                _,
                _,
                _,
            >(*self.__layout.__alloc_mut(), self.__layout.__end_ptr_mut(), __args, __args_2);
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_string_pair(__args, __args_2);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}

impl vector<Variable, allocator<Variable>> {
    #[inline]
    pub unsafe fn emplace_variable(
        &self,
        __position: __wrap_iter<Ptr<Variable>>,
        __args: Ptr<Variable>,
    ) -> __wrap_iter<Ptr<Variable>> {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if self.size() != self.capacity() {
            let end = self.__layout.__end_ptr_mut();
            if p == end {
                self.__emplace_back_assume_capacity(__args);
            } else {
                rt::local!(
                    __temp_value<Variable>,
                    tmp = __temp_value::<Variable>::construct::<Variable, Ptr<Variable>>(
                        self.__layout.__alloc_mut(),
                        __args
                    )
                );
                self.__move_range_3(p, end, p.add(1));
                p.assign_move(tmp.get());
            }
        } else {
            rt::scoped!(
                __split_buffer<Variable>,
                v = __split_buffer::new(
                    self.__recommend(self.size().wrapping_add(1)),
                    rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                    *self.__layout.__alloc_mut()
                )
            );
            v.emplace_back_move::<33>(__args);
            p = self.__layout.__relocate_with_pivot(v.p(), p);
        }
        self.__make_iter(p)
    }
}

impl vector<usize, allocator<usize>> {
    #[inline]
    pub unsafe fn emplace_usize(
        &self,
        __position: __wrap_iter<Ptr<usize>>,
        __args: Ptr<usize>,
    ) -> __wrap_iter<Ptr<usize>> {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if self.size() != self.capacity() {
            let end = self.__layout.__end_ptr_mut();
            if p == end {
                self.__emplace_back_assume_capacity_2::<Ptr<usize>>(__args);
            } else {
                rt::local!(
                    __temp_value<usize>,
                    tmp = __temp_value::<usize>::construct::<Ptr<usize>, usize>(self.__layout.__alloc_mut(), *__args)
                );
                self.__move_range_2(p, end, p.add(1));
                *p.m() = *tmp.get();
            }
        } else {
            rt::scoped!(
                SplitBufferUsize,
                v = SplitBufferUsize::new_2(
                    self.__recommend(self.size().wrapping_add(1)),
                    rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                    *self.__layout.__alloc_mut()
                )
            );
            v.emplace_back(__args);
            p = self.__layout.__relocate_with_pivot(v.p(), p);
        }
        self.__make_iter(p)
    }
}

impl VectorBool {
    #[inline]
    pub unsafe fn begin_mut(&self) -> __bit_iterator<Self, false> { self.__make_iter_mut(0) }

    #[inline]
    pub unsafe fn clear(&self) { self.m().__size = 0; }

    #[inline]
    pub unsafe fn assign(&self, __n: usize, __x: Ptr<bool>) {
        self.m().__size = 0;
        if __n > 0 {
            let c = self.capacity();
            if __n <= c {
                self.m().__size = __n;
            } else {
                rt::scoped!(Self, v = Self::with_bool(self.get_allocator()));
                v.reserve(self.__recommend(__n));
                v.__size = __n;
                self.swap(v.p());
            }
            fill_n(self.begin_mut(), __n, __x);
        }
    }
}
