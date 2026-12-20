//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/erase.h, third_party/libc++/src/include/__vector/layout.h, third_party/libc++/src/include/__vector/vector.h, third_party/libc++/src/include/__vector/vector_bool.h

use crate::experimental::redline::commands::roundtrip_command::HarnessRunClosure;
use crate::experimental::redline::copies::lib::algorithm::{__copy, __copy_n};
use crate::experimental::redline::copies::lib::memory::{
    __uninitialized_allocator_copy_string, __uninitialized_allocator_copy_tunable,
};
use crate::experimental::redline::core_::builder::{KnownKey, Variable};
use crate::experimental::redline::core_::environment::{ArgSpec, BuiltinFunction, NativeFunction, OptionKey};
use crate::experimental::redline::core_::environment_typed::EnvironmentAddTypedModelClosure;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::generators::api_generators::{HideEnclosingFunctionsClosure, Param};
use crate::lib::algorithm::{fill_n, remove_if_2, remove_if_3};
use crate::lib::bit_reference::BitIteratorBool;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{WrapIterStringView, __wrap_iter, distance_4, next, sub_wrap_iter_ptr_wrap_iter};
use crate::lib::memory::{AllocatorTraitsStringBasicString, allocator, allocator_traits};
use crate::lib::split_buffer::{
    SplitBufferSizeLayoutStatementPtrVectorAllocator, SplitBufferSizeLayoutStringAllocator,
    SplitBufferSizeLayoutThread, SplitBufferUsizeAllocator, __split_buffer,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::thread::thread;
use crate::lib::utility::{
    PairStringBasicStringConstStringBasicStringConst, __exception_guard_noexceptions, __make_exception_guard,
};
use crate::lib::vector::{
    VectorAmplifyStrategyInfo, VectorApiGenerator, VectorArgSpec, VectorBinding, VectorBooleanMethodCallCandidate,
    VectorBuilderSlotAllocator, VectorBuilderSlotPairAllocator, VectorBuiltinFunction, VectorBuiltinGlobalPtrAllocator,
    VectorBuiltinGlobalPtrPairAllocator, VectorComponent, VectorConstructTransactionAmplifyStrategyInfo,
    VectorConstructTransactionApiGenerator, VectorConstructTransactionArgSpec, VectorConstructTransactionBinding,
    VectorConstructTransactionBuiltinFunction, VectorConstructTransactionBuiltinGlobal,
    VectorConstructTransactionBuiltinType, VectorConstructTransactionCaptureTrigger,
    VectorConstructTransactionComponent, VectorConstructTransactionExpression, VectorConstructTransactionFakeComponent,
    VectorConstructTransactionFileResult, VectorConstructTransactionGenerator, VectorConstructTransactionJsType,
    VectorConstructTransactionJsonValue, VectorConstructTransactionKnownKey, VectorConstructTransactionMutator,
    VectorConstructTransactionNativeFunction, VectorConstructTransactionNodePtrAllocator,
    VectorConstructTransactionOptionKey, VectorConstructTransactionParam, VectorConstructTransactionParamSpec,
    VectorConstructTransactionPrivateName, VectorConstructTransactionProgramPtr, VectorConstructTransactionRule,
    VectorConstructTransactionScope, VectorConstructTransactionShapesGenerator, VectorConstructTransactionStatement,
    VectorConstructTransactionStringAllocator, VectorConstructTransactionStringPairAllocatorJsonValue,
    VectorConstructTransactionStringViewPairAllocatorI32, VectorConstructTransactionStringViewPairAllocatorStringView,
    VectorConstructTransactionSwitchCase, VectorConstructTransactionTemplateElement, VectorConstructTransactionTunable,
    VectorConstructTransactionU32PairAllocatorF64, VectorConstructTransactionVariable,
    VectorConstructTransactionVariableDeclarator, VectorDestroyVectorTunable, VectorElementOfImplCorpusTypeAllocator,
    VectorExploreProbe, VectorExpressionPtrAllocator, VectorExpressionSimplifierSlot, VectorFakeComponent,
    VectorGenContext, VectorGenReturnOverrideAccessor, VectorGenReturnOverrideReceiver, VectorGeneratorPtrAllocator,
    VectorHostObject, VectorJsType, VectorKnownKeyAllocator, VectorKnownKeyPtrAllocator, VectorLayoutArgSpec,
    VectorLayoutKnownKeyAllocator, VectorLayoutOptionKey, VectorLayoutParam, VectorLayoutStatementPtrVectorAllocator,
    VectorLayoutStringAllocator, VectorLayoutThread, VectorLayoutTunable, VectorLayoutWasmType, VectorMemberSlot,
    VectorMutatorPtrAllocator, VectorNativeFunction, VectorNodePtrAllocator, VectorOptionKey, VectorParam,
    VectorParamSpec, VectorPrivateNameAllocator, VectorPrivateNamePtrAllocator, VectorProgramPtr,
    VectorReducerPtrAllocator, VectorReducerUniquePtrAllocator, VectorShapesGenerator, VectorStatementPtrAllocator,
    VectorStatementPtrVectorAllocator, VectorStatementPtrVectorPtrAllocator, VectorStringAllocator,
    VectorStringPairAllocatorString, VectorStringViewPairAllocatorBool, VectorStringViewPairAllocatorExpression,
    VectorStringViewPairAllocatorI32, VectorSwitchCase, VectorThread, VectorTunable, VectorU32PairAllocatorF64,
    VectorUsizeVectorAllocator, VectorVariableAllocator, VectorVariableDeclarator, VectorVariablePtrAllocator,
    VectorViewInfoAllocator, VectorViewInfoPtrAllocator, VectorWasmType,
};
use crate::src::copies::lib::vector::VectorBoolAllocator;

#[inline]
pub unsafe fn erase_if_builtin_function(
    __c: *mut VectorBuiltinFunction,
    __pred: EnvironmentAddTypedModelClosure,
) -> usize {
    let old_size = VectorBuiltinFunction::size(__c);
    VectorBuiltinFunction::erase_wrap_iter(
        __c,
        __wrap_iter::<*const BuiltinFunction>::from_ptr(
            remove_if_2::<BuiltinFunction, EnvironmentAddTypedModelClosure>(
                VectorBuiltinFunction::begin(__c),
                VectorBuiltinFunction::end(__c),
                __pred,
            ),
        ),
        __wrap_iter::<*const BuiltinFunction>::from_ptr(VectorBuiltinFunction::end(__c)),
    );
    old_size.wrapping_sub(VectorBuiltinFunction::size(__c))
}

#[inline]
pub unsafe fn erase_if_variable(__c: *mut VectorVariableAllocator, __pred: HideEnclosingFunctionsClosure) -> usize {
    let old_size = VectorVariableAllocator::size(__c);
    VectorVariableAllocator::erase_wrap_iter_ptr___wrap_iter_2::<33>(
        __c,
        __wrap_iter::<*const Variable>::from_ptr(remove_if_3::<Variable, HideEnclosingFunctionsClosure>(
            VectorVariableAllocator::begin(__c),
            VectorVariableAllocator::end(__c),
            __pred,
        )),
        __wrap_iter::<*const Variable>::from_ptr(VectorVariableAllocator::end(__c)),
    );
    old_size.wrapping_sub(VectorVariableAllocator::size(__c))
}

impl VectorLayoutThread {
    #[inline]
    pub unsafe fn __relocate_thread(this: *mut Self, __buffer: *mut __split_buffer<thread>) {
        SplitBufferSizeLayoutThread::__relocate_thread(
            __buffer as *mut SplitBufferSizeLayoutThread,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl rt::Destroy for VectorConstructTransactionComponent {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionComponent) {
        VectorConstructTransactionComponent::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTunable {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTunable) { VectorConstructTransactionTunable::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionFakeComponent {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFakeComponent) {
        VectorConstructTransactionFakeComponent::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionFileResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFileResult) {
        VectorConstructTransactionFileResult::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionParam {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionParam) { VectorConstructTransactionParam::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionRule {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionRule) { VectorConstructTransactionRule::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionAmplifyStrategyInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionAmplifyStrategyInfo) {
        VectorConstructTransactionAmplifyStrategyInfo::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionApiGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionApiGenerator) {
        VectorConstructTransactionApiGenerator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionArgSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionArgSpec) { VectorConstructTransactionArgSpec::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionBuiltinFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBuiltinFunction) {
        VectorConstructTransactionBuiltinFunction::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionBuiltinGlobal {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBuiltinGlobal) {
        VectorConstructTransactionBuiltinGlobal::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionBuiltinType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBuiltinType) {
        VectorConstructTransactionBuiltinType::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCaptureTrigger {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCaptureTrigger) {
        VectorConstructTransactionCaptureTrigger::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionGenerator) {
        VectorConstructTransactionGenerator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionJsType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionJsType) { VectorConstructTransactionJsType::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionJsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionJsonValue) {
        VectorConstructTransactionJsonValue::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionKnownKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionKnownKey) {
        VectorConstructTransactionKnownKey::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionMutator) { VectorConstructTransactionMutator::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionNativeFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionNativeFunction) {
        VectorConstructTransactionNativeFunction::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionOptionKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionOptionKey) {
        VectorConstructTransactionOptionKey::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionParamSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionParamSpec) {
        VectorConstructTransactionParamSpec::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionPrivateName {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPrivateName) {
        VectorConstructTransactionPrivateName::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionShapesGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionShapesGenerator) {
        VectorConstructTransactionShapesGenerator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionVariable {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionVariable) {
        VectorConstructTransactionVariable::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionBinding {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBinding) { VectorConstructTransactionBinding::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionExpression) {
        VectorConstructTransactionExpression::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionNodePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionNodePtrAllocator) {
        VectorConstructTransactionNodePtrAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionScope) { VectorConstructTransactionScope::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStatement) {
        VectorConstructTransactionStatement::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionSwitchCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSwitchCase) {
        VectorConstructTransactionSwitchCase::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTemplateElement {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTemplateElement) {
        VectorConstructTransactionTemplateElement::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionVariableDeclarator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionVariableDeclarator) {
        VectorConstructTransactionVariableDeclarator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringPairAllocatorJsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringPairAllocatorJsonValue) {
        VectorConstructTransactionStringPairAllocatorJsonValue::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringViewPairAllocatorI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringViewPairAllocatorI32) {
        VectorConstructTransactionStringViewPairAllocatorI32::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringViewPairAllocatorStringView {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringViewPairAllocatorStringView) {
        VectorConstructTransactionStringViewPairAllocatorStringView::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU32PairAllocatorF64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU32PairAllocatorF64) {
        VectorConstructTransactionU32PairAllocatorF64::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionProgramPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionProgramPtr) {
        VectorConstructTransactionProgramPtr::destroy(this)
    }
}

impl VectorTunable {
    #[inline]
    pub unsafe fn construct_with_first_first_tunable(
        this: *mut Self,
        __first: __wrap_iter<*const *mut Tunable>,
        __last: __wrap_iter<*const *mut Tunable>,
    ) {
        (*this).__layout = VectorLayoutTunable::new();
        let n = distance_4::<__wrap_iter<*const *mut Tunable>, *const *mut Tunable>(__first, __last) as usize;
        Self::__init_with_size_tunable(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn __init_with_size_tunable(
        this: *mut Self,
        __first: __wrap_iter<*const *mut Tunable>,
        __last: __wrap_iter<*const *mut Tunable>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<VectorDestroyVectorTunable>);
        __make_exception_guard::<__exception_guard_noexceptions<VectorDestroyVectorTunable>, VectorDestroyVectorTunable>(
            &raw mut guard,
            VectorDestroyVectorTunable::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_tunable(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<VectorDestroyVectorTunable>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_tunable(
        this: *mut Self,
        __first: __wrap_iter<*const *mut Tunable>,
        __last: __wrap_iter<*const *mut Tunable>,
        __n: usize,
    ) {
        rt::scoped!(VectorConstructTransactionTunable, tx = VectorConstructTransactionTunable::new(this, __n));
        tx.__pos = __uninitialized_allocator_copy_tunable(
            VectorLayoutTunable::__alloc(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }
}

impl VectorParam {
    #[inline]
    pub unsafe fn construct_from_initializer_list_param(this: *mut Self, __il: initializer_list<Param>) {
        (*this).__layout = VectorLayoutParam::new();
        Self::__init_with_size_ptr_2::<17>(this, __il.begin(), __il.end(), __il.size());
    }
}

impl VectorArgSpec {
    #[inline]
    pub unsafe fn construct_from_initializer_list_arg_spec(this: *mut Self, __il: initializer_list<ArgSpec>) {
        (*this).__layout = VectorLayoutArgSpec::new();
        Self::__init_with_size_ptr_2::<34>(this, __il.begin(), __il.end(), __il.size());
    }
}

impl VectorKnownKeyAllocator {
    #[inline]
    pub unsafe fn construct_from_initializer_list_known_key(this: *mut Self, __il: initializer_list<KnownKey>) {
        (*this).__layout = VectorLayoutKnownKeyAllocator::new();
        Self::__init_with_size_ptr_2::<25>(this, __il.begin(), __il.end(), __il.size());
    }
}

impl VectorOptionKey {
    #[inline]
    pub unsafe fn construct_from_initializer_list_option_key(this: *mut Self, __il: initializer_list<OptionKey>) {
        (*this).__layout = VectorLayoutOptionKey::new();
        Self::__init_with_size_ptr_2::<57>(this, __il.begin(), __il.end(), __il.size());
    }
}

impl VectorNativeFunction {
    #[inline]
    pub unsafe fn assign_initializer_list_native_function(
        this: *mut Self,
        __il: initializer_list<NativeFunction>,
    ) -> *mut Self {
        Self::assign_first_ptr_3::<21>(this, __il.begin(), __il.end());
        this
    }
}

impl VectorStringAllocator {
    #[inline]
    pub unsafe fn assign_first_string_view(this: *mut Self, __first: WrapIterStringView, __last: WrapIterStringView) {
        Self::__assign_with_size_string_view(
            this,
            __first,
            __last,
            distance_4::<WrapIterStringView, *const basic_string_view<i8, CharTraitsI8>>(__first, __last),
        );
    }

    #[inline]
    pub unsafe fn insert_with_last_string_ptr___wrap_iter(
        this: *mut Self,
        __position: __wrap_iter<*const basic_string<i8>>,
        __first: __wrap_iter<*const basic_string<i8>>,
        __last: __wrap_iter<*const basic_string<i8>>,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        Self::__insert_with_size_string_ptr___wrap_iter(
            this,
            __position,
            __first,
            __last,
            distance_4::<__wrap_iter<*const basic_string<i8>>, *const basic_string<i8>>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert_with_last_string_ptr___wrap_iter_2(
        this: *mut Self,
        __position: __wrap_iter<*const basic_string<i8>>,
        __first: __wrap_iter<*mut basic_string<i8>>,
        __last: __wrap_iter<*mut basic_string<i8>>,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        Self::__insert_with_size_string_ptr___wrap_iter_2(
            this,
            __position,
            __first,
            __last,
            distance_4::<__wrap_iter<*mut basic_string<i8>>, *mut basic_string<i8>>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_string_basic_string(
        this: *mut Self,
        __first: __wrap_iter<*mut basic_string<i8>>,
        __last: __wrap_iter<*mut basic_string<i8>>,
        __n: usize,
    ) {
        rt::scoped!(
            VectorConstructTransactionStringAllocator,
            tx = VectorConstructTransactionStringAllocator::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy_string(
            VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    // The `_Iterator` in `*_with_size` functions can be input-only only if called from `*_range` (since C++23).
    // Otherwise, `_Iterator` is a forward iterator.

    #[inline]
    pub unsafe fn __assign_with_size_string_view(
        this: *mut Self,
        __first: WrapIterStringView,
        __last: WrapIterStringView,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __copy_n(
                    __first,
                    size as isize,
                    VectorLayoutStringAllocator::__begin_ptr(&raw mut (*this).__layout),
                )
                .__in;
                Self::__construct_at_end_first_9::<WrapIterStringView, basic_string_view<i8, CharTraitsI8>>(
                    this,
                    mid,
                    __last,
                    new_size.wrapping_sub(size),
                );
            } else {
                let m =
                    __copy(__first, __last, VectorLayoutStringAllocator::__begin_ptr(&raw mut (*this).__layout)).__out;
                Self::__destruct_at_end_ptr(this, m);
            }
        } else {
            Self::__vdeallocate_2(this);
            Self::__vallocate(this, Self::__recommend(this, new_size));
            Self::__construct_at_end_first_9::<WrapIterStringView, basic_string_view<i8, CharTraitsI8>>(
                this, __first, __last, new_size,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_view(
        this: *mut Self,
        __args: *const basic_string_view<i8, CharTraitsI8>,
    ) -> *mut basic_string<i8> {
        rt::object!(
            v = __split_buffer::<basic_string<i8>>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutStringAllocator::end(v as *mut SplitBufferSizeLayoutStringAllocator);
        AllocatorTraitsStringBasicString::construct_string_2::<basic_string_view<i8, CharTraitsI8>>(
            *VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout),
            end,
            *__args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutStringAllocator::__set_sentinel(v as *mut SplitBufferSizeLayoutStringAllocator, end);
        VectorLayoutStringAllocator::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_view(
        this: *mut Self,
        __args: *const basic_string_view<i8, CharTraitsI8>,
    ) -> *mut basic_string<i8> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsStringBasicString::construct_string_2::<basic_string_view<i8, CharTraitsI8>>(
                *VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutStringAllocator::__end_ptr(&raw mut (*this).__layout),
                *__args,
            );
            VectorLayoutStringAllocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string_view(this, __args);
        }
        VectorLayoutStringAllocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn __insert_with_size_string_ptr___wrap_iter(
        this: *mut Self,
        __position: __wrap_iter<*const basic_string<i8>>,
        __first: __wrap_iter<*const basic_string<i8>>,
        __last: __wrap_iter<*const basic_string<i8>>,
        __n: isize,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        let mut p = VectorLayoutStringAllocator::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<basic_string<i8>>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= VectorLayoutStringAllocator::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = VectorLayoutStringAllocator::__end_ptr(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<__wrap_iter<*const basic_string<i8>>>(__first, dx);
                    Self::__construct_at_end_first_11::<__wrap_iter<*const basic_string<i8>>>(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range_string(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_ptr___wrap_iter_2(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_string(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_ptr___wrap_iter_2(this, __first, __n, p);
                }
            } else {
                rt::object!(
                    v = __split_buffer::<basic_string<i8>>::construct(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, VectorLayoutStringAllocator::__begin_ptr(&raw mut (*this).__layout)) as usize,
                        *VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<basic_string<i8>>::__construct_at_end_with_size_string_ptr___wrap_iter(
                    v,
                    __first,
                    __n as usize,
                );
                p = VectorLayoutStringAllocator::__relocate_with_pivot::<__split_buffer<basic_string<i8>>>(
                    &raw mut (*this).__layout,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_string_ptr___wrap_iter_2(
        this: *mut Self,
        __position: __wrap_iter<*const basic_string<i8>>,
        __first: __wrap_iter<*mut basic_string<i8>>,
        __last: __wrap_iter<*mut basic_string<i8>>,
        __n: isize,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        let mut p = VectorLayoutStringAllocator::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<basic_string<i8>>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= VectorLayoutStringAllocator::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = VectorLayoutStringAllocator::__end_ptr(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<__wrap_iter<*mut basic_string<i8>>>(__first, dx);
                    Self::__construct_at_end_first_string_basic_string(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_string(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_ptr___wrap_iter(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_string(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_ptr___wrap_iter(this, __first, __n, p);
                }
            } else {
                rt::object!(
                    v = __split_buffer::<basic_string<i8>>::construct(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, VectorLayoutStringAllocator::__begin_ptr(&raw mut (*this).__layout)) as usize,
                        *VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<basic_string<i8>>::__construct_at_end_with_size_string_ptr___wrap_iter_2(
                    v,
                    __first,
                    __n as usize,
                );
                p = VectorLayoutStringAllocator::__relocate_with_pivot::<__split_buffer<basic_string<i8>>>(
                    &raw mut (*this).__layout,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl VectorStringPairAllocatorString {
    ///
    /// [vector.modifiers], modifiers
    ///
    #[inline]
    pub unsafe fn push_back_string_pair(this: *mut Self, __x: *const PairStringBasicStringConstStringBasicStringConst) {
        Self::emplace_back_14::<*const PairStringBasicStringConstStringBasicStringConst>(this, __x);
    }
}

impl VectorElementOfImplCorpusTypeAllocator {
    #[inline]
    pub unsafe fn insert_usize(
        this: *mut Self,
        __position: __wrap_iter<*const usize>,
        __x: *const usize,
    ) -> __wrap_iter<*mut usize> {
        Self::emplace::<SplitBufferUsizeAllocator>(this, __position, __x)
    }
}

impl rt::Destroy for VectorGenReturnOverrideAccessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGenReturnOverrideAccessor) { VectorGenReturnOverrideAccessor::destroy(this) }
}

impl rt::Destroy for VectorBooleanMethodCallCandidate {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBooleanMethodCallCandidate) { VectorBooleanMethodCallCandidate::destroy(this) }
}

impl rt::Destroy for VectorGenReturnOverrideReceiver {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGenReturnOverrideReceiver) { VectorGenReturnOverrideReceiver::destroy(this) }
}

impl rt::Destroy for VectorViewInfoPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorViewInfoPtrAllocator) { VectorViewInfoPtrAllocator::destroy(this) }
}

impl rt::Destroy for VectorBuiltinGlobalPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBuiltinGlobalPtrAllocator) { VectorBuiltinGlobalPtrAllocator::destroy(this) }
}

impl rt::Destroy for VectorComponent {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorComponent) { VectorComponent::destroy(this) }
}

impl rt::Destroy for VectorKnownKeyPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorKnownKeyPtrAllocator) { VectorKnownKeyPtrAllocator::destroy(this) }
}

impl rt::Destroy for VectorPrivateNamePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPrivateNamePtrAllocator) { VectorPrivateNamePtrAllocator::destroy(this) }
}

impl rt::Destroy for VectorTunable {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTunable) { VectorTunable::destroy(this) }
}

impl rt::Destroy for VectorVariablePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorVariablePtrAllocator) { VectorVariablePtrAllocator::destroy(this) }
}

impl rt::Destroy for VectorExpressionSimplifierSlot {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorExpressionSimplifierSlot) { VectorExpressionSimplifierSlot::destroy(this) }
}

impl rt::Destroy for VectorFakeComponent {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFakeComponent) { VectorFakeComponent::destroy(this) }
}

impl rt::Destroy for VectorHostObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorHostObject) { VectorHostObject::destroy(this) }
}

impl rt::Destroy for VectorParam {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorParam) { VectorParam::destroy(this) }
}

impl rt::Destroy for VectorViewInfoAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorViewInfoAllocator) { VectorViewInfoAllocator::destroy(this) }
}

impl rt::Destroy for VectorAmplifyStrategyInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorAmplifyStrategyInfo) { VectorAmplifyStrategyInfo::destroy_2(this) }
}

impl rt::Destroy for VectorApiGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorApiGenerator) { VectorApiGenerator::destroy(this) }
}

impl rt::Destroy for VectorArgSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorArgSpec) { VectorArgSpec::destroy(this) }
}

impl rt::Destroy for VectorMemberSlot {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorMemberSlot) { VectorMemberSlot::destroy(this) }
}

impl rt::Destroy for VectorBuilderSlotAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBuilderSlotAllocator) { VectorBuilderSlotAllocator::destroy(this) }
}

impl rt::Destroy for VectorBuiltinFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBuiltinFunction) { VectorBuiltinFunction::destroy(this) }
}

impl rt::Destroy for VectorExploreProbe {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorExploreProbe) { VectorExploreProbe::destroy_2(this) }
}

impl rt::Destroy for VectorGenContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGenContext) { VectorGenContext::destroy_2(this) }
}

impl rt::Destroy for VectorGeneratorPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGeneratorPtrAllocator) { VectorGeneratorPtrAllocator::destroy(this) }
}

impl rt::Destroy for VectorJsType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorJsType) { VectorJsType::destroy(this) }
}

impl rt::Destroy for VectorKnownKeyAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorKnownKeyAllocator) { VectorKnownKeyAllocator::destroy(this) }
}

impl rt::Destroy for VectorMutatorPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorMutatorPtrAllocator) { VectorMutatorPtrAllocator::destroy(this) }
}

impl rt::Destroy for VectorOptionKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorOptionKey) { VectorOptionKey::destroy(this) }
}

impl rt::Destroy for VectorParamSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorParamSpec) { VectorParamSpec::destroy(this) }
}

impl rt::Destroy for VectorPrivateNameAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPrivateNameAllocator) { VectorPrivateNameAllocator::destroy(this) }
}

impl rt::Destroy for VectorReducerPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorReducerPtrAllocator) { VectorReducerPtrAllocator::destroy(this) }
}

impl rt::Destroy for VectorShapesGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorShapesGenerator) { VectorShapesGenerator::destroy(this) }
}

impl rt::Destroy for VectorVariableAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorVariableAllocator) { VectorVariableAllocator::destroy(this) }
}

impl rt::Destroy for VectorBinding {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBinding) { VectorBinding::destroy(this) }
}

impl rt::Destroy for VectorExpressionPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorExpressionPtrAllocator) { VectorExpressionPtrAllocator::destroy(this) }
}

impl rt::Destroy for VectorNodePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNodePtrAllocator) { VectorNodePtrAllocator::destroy(this) }
}

impl rt::Destroy for VectorStatementPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStatementPtrAllocator) { VectorStatementPtrAllocator::destroy(this) }
}

impl rt::Destroy for VectorSwitchCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSwitchCase) { VectorSwitchCase::destroy(this) }
}

impl rt::Destroy for VectorVariableDeclarator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorVariableDeclarator) { VectorVariableDeclarator::destroy(this) }
}

impl rt::Destroy for VectorBuiltinGlobalPtrPairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBuiltinGlobalPtrPairAllocator) {
        VectorBuiltinGlobalPtrPairAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorBuilderSlotPairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBuilderSlotPairAllocator) { VectorBuilderSlotPairAllocator::destroy(this) }
}

impl rt::Destroy for VectorStringViewPairAllocatorBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringViewPairAllocatorBool) { VectorStringViewPairAllocatorBool::destroy(this) }
}

impl rt::Destroy for VectorStringViewPairAllocatorI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringViewPairAllocatorI32) { VectorStringViewPairAllocatorI32::destroy(this) }
}

impl rt::Destroy for VectorStringViewPairAllocatorExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringViewPairAllocatorExpression) {
        VectorStringViewPairAllocatorExpression::destroy(this)
    }
}

impl rt::Destroy for VectorU32PairAllocatorF64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU32PairAllocatorF64) { VectorU32PairAllocatorF64::destroy(this) }
}

impl rt::Destroy for VectorProgramPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorProgramPtr) { VectorProgramPtr::destroy_2(this) }
}

impl rt::Destroy for VectorThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorThread) { VectorThread::destroy_thread(this) }
}

impl rt::Destroy for VectorReducerUniquePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorReducerUniquePtrAllocator) { VectorReducerUniquePtrAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorStatementPtrVectorPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStatementPtrVectorPtrAllocator) {
        VectorStatementPtrVectorPtrAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorStatementPtrVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStatementPtrVectorAllocator) {
        VectorStatementPtrVectorAllocator::destroy_2(this)
    }
}

impl rt::Destroy for VectorUsizeVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizeVectorAllocator) { VectorUsizeVectorAllocator::destroy_2(this) }
}

impl VectorThread {
    #[inline]
    pub unsafe fn reserve_thread(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::object!(
                v = __split_buffer::<thread>::construct(
                    __n,
                    Self::size(this),
                    *VectorLayoutThread::__alloc(&raw mut (*this).__layout)
                )
            );
            VectorLayoutThread::__relocate_thread(&raw mut (*this).__layout, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_run_closure(this: *mut Self, __args: *mut HarnessRunClosure) -> *mut thread {
        rt::object!(
            v = __split_buffer::<thread>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutThread::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutThread::end(v as *mut SplitBufferSizeLayoutThread);
        allocator_traits::<allocator<thread>>::construct_thread(
            *VectorLayoutThread::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutThread::__set_sentinel(v as *mut SplitBufferSizeLayoutThread, end);
        VectorLayoutThread::__relocate_thread(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_run_closure(this: *mut Self, __args: *mut HarnessRunClosure) -> *mut thread {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<thread>>::construct_thread(
                *VectorLayoutThread::__alloc(&raw mut (*this).__layout),
                VectorLayoutThread::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutThread::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_run_closure(this, __args);
        }
        VectorLayoutThread::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorStatementPtrVectorAllocator {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_statement(
        this: *mut Self,
        __args: *mut VectorStatementPtrAllocator,
    ) -> *mut VectorStatementPtrAllocator {
        rt::object!(
            v = __split_buffer::<VectorStatementPtrAllocator>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutStatementPtrVectorAllocator::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutStatementPtrVectorAllocator::end(
            v as *mut SplitBufferSizeLayoutStatementPtrVectorAllocator,
        );
        allocator_traits::<allocator<VectorStatementPtrAllocator>>::construct_statement(
            *VectorLayoutStatementPtrVectorAllocator::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutStatementPtrVectorAllocator::__set_sentinel(
            v as *mut SplitBufferSizeLayoutStatementPtrVectorAllocator,
            end,
        );
        VectorLayoutStatementPtrVectorAllocator::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_statement(
        this: *mut Self,
        __args: *mut VectorStatementPtrAllocator,
    ) -> *mut VectorStatementPtrAllocator {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<VectorStatementPtrAllocator>>::construct_statement(
                *VectorLayoutStatementPtrVectorAllocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutStatementPtrVectorAllocator::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutStatementPtrVectorAllocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_statement(this, __args);
        }
        VectorLayoutStatementPtrVectorAllocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorWasmType {
    #[inline]
    pub unsafe fn resize_with_x_u8(this: *mut Self, __new_size: usize, __x: *const u8) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end_with_x(this, __new_size.wrapping_sub(current_size), __x);
            } else {
                rt::object!(
                    v = __split_buffer::<u8>::construct_usize(
                        Self::__recommend(this, __new_size),
                        current_size,
                        *VectorLayoutWasmType::__alloc(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<u8>::__construct_at_end_with_x(v, __new_size.wrapping_sub(current_size), __x);
                VectorLayoutWasmType::__relocate_split_buffer_ref_2(&raw mut (*this).__layout, v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(this, VectorLayoutWasmType::__begin_ptr(&raw mut (*this).__layout).add(__new_size));
        }
    }
}

impl VectorBoolAllocator {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> BitIteratorBool { Self::__make_iter(this, 0) }

    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).__size = 0; }

    #[inline]
    pub unsafe fn assign(this: *mut Self, __n: usize, __x: *const bool) {
        (*this).__size = 0;
        if __n > 0 {
            let c = Self::capacity(this);
            if __n <= c {
                (*this).__size = __n;
            } else {
                rt::scoped!(Self, v = Self::with_a(Self::get_allocator(this)));
                Self::reserve(&raw mut v, Self::__recommend(this, __n));
                v.__size = __n;
                Self::swap(this, &raw mut v);
            }
            fill_n::<BitIteratorBool, usize, bool>(Self::begin(this), __n, __x);
        }
    }
}
