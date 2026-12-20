//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/erase.h, third_party/libc++/src/include/__vector/layout.h, third_party/libc++/src/include/__vector/vector.h, third_party/libc++/src/include/__vector/vector_bool.h

use std::marker::PhantomData;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::roundtrip_command::HarnessRunClosure;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::copies::lib::algorithm;
use crate::experimental::redline::copies::lib::algorithm::{__copy_n, remove_if_variable};
use crate::experimental::redline::copies::lib::memory::{
    __uninitialized_allocator_copy_string, __uninitialized_allocator_copy_tunable,
};
use crate::experimental::redline::core_::builder::{BuilderSlot, KnownKey, MemberSlot, PrivateName, Variable};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{
    ArgSpec, BuiltinFunction, BuiltinGlobal, DiscoveredApi, NativeFunction, OptionKey,
};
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
use crate::imports::__libcpp_verbose_abort;
use crate::lib::algorithm::{__copy, __copy_n_2, __unwrap_iter_impl, fill_n};
use crate::lib::bit_reference::__bit_iterator;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, distance, distance_2, next, sub_wrap_iter_ptr_wrap_iter};
use crate::lib::memory::{AllocatorTraitsStatementPtr, ProgramPtr, allocator, allocator_traits};
use crate::lib::split_buffer::{
    SplitBufferSizeLayoutStatementAllocator, SplitBufferSizeLayoutStringPairJsonValue,
    SplitBufferSizeLayoutStringPairString, SplitBufferUsize, __split_buffer, __split_buffer_size_layout,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::thread::thread;
use crate::lib::utility::{__exception_guard_noexceptions, __make_exception_guard, pair};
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
    VectorConstructTransactionStatement, VectorConstructTransactionStringAllocator,
    VectorConstructTransactionStringPairJsonValue, VectorConstructTransactionStringViewPairI32,
    VectorConstructTransactionStringViewPairStringView, VectorConstructTransactionSwitchCase,
    VectorConstructTransactionTemplateElement, VectorConstructTransactionTunable, VectorConstructTransactionU32PairF64,
    VectorConstructTransactionVariable, VectorConstructTransactionVariableDeclarator, VectorDestroyVectorTunable,
    VectorLayoutStatement, VectorLayoutStringPairJsonValue, VectorLayoutStringPairString, VectorReducer,
    VectorStatement, VectorStatementPtr, VectorStringPairJsonValue, VectorStringPairString, VectorStringViewBool,
    VectorStringViewExpression, VectorStringViewI32, VectorU32PairF64, VectorUsizeVector, __vector_layout, vector,
};
use crate::src::copies::lib::vector::VectorBool;

#[inline]
pub unsafe fn erase_if(
    __c: *mut vector<Variable, allocator<Variable>>,
    __pred: impl Fn(*const Variable) -> bool + Copy,
) -> usize {
    let old_size = vector::size(__c);
    vector::erase_wrap_iter_ptr___wrap_iter_2::<33>(
        __c,
        __wrap_iter::from_ptr(remove_if_variable(vector::begin_mut(__c), vector::end_mut(__c), __pred)),
        __wrap_iter::from_ptr(vector::end_mut(__c)),
    );
    old_size.wrapping_sub(vector::size(__c))
}

impl __vector_layout<thread, allocator<thread>> {
    #[inline]
    pub unsafe fn __relocate_thread(this: *mut Self, __buffer: *mut __split_buffer<thread>) {
        __split_buffer_size_layout::<__split_buffer<thread>, thread>::__relocate_thread(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<thread>, thread>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl __vector_layout<usize, allocator<usize>> {
    #[inline]
    pub unsafe fn __relocate_with_pivot_usize(
        this: *mut Self,
        __buffer: *mut SplitBufferUsize,
        __pivot: *mut usize,
    ) -> *mut usize {
        let result = __split_buffer_size_layout::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout<SplitBufferUsize, usize>,
            __pivot,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
        result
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

impl rt::Destroy for VectorConstructTransactionNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionNodeAllocator) {
        VectorConstructTransactionNodeAllocator::destroy(this)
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

impl rt::Destroy for VectorConstructTransactionStringPairJsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringPairJsonValue) {
        VectorConstructTransactionStringPairJsonValue::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringViewPairI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringViewPairI32) {
        VectorConstructTransactionStringViewPairI32::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringViewPairStringView {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringViewPairStringView) {
        VectorConstructTransactionStringViewPairStringView::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU32PairF64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU32PairF64) {
        VectorConstructTransactionU32PairF64::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionProgramPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionProgramPtr) {
        VectorConstructTransactionProgramPtr::destroy(this)
    }
}

impl vector<*const Tunable, allocator<*const Tunable>> {
    #[inline]
    pub unsafe fn with_first_first_tunable(
        __first: __wrap_iter<*const *mut Tunable>,
        __last: __wrap_iter<*const *mut Tunable>,
    ) -> Self {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let n = distance_2(__first, __last) as usize;
        Self::__init_with_size_tunable(&raw mut this, __first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn __init_with_size_tunable(
        this: *mut Self,
        __first: __wrap_iter<*const *mut Tunable>,
        __last: __wrap_iter<*const *mut Tunable>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<VectorDestroyVectorTunable>);
        __make_exception_guard(&raw mut guard, VectorDestroyVectorTunable::new(this));
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_tunable(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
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
            __vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }
}

impl vector<Param, allocator<Param>> {
    #[inline]
    pub unsafe fn from_initializer_list_param(__il: initializer_list<Param>) -> Self {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        Self::__init_with_size_ptr::<17>(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }
}

impl vector<ArgSpec, allocator<ArgSpec>> {
    #[inline]
    pub unsafe fn from_initializer_list_arg_spec(__il: initializer_list<ArgSpec>) -> Self {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        Self::__init_with_size_ptr::<34>(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }
}

impl vector<KnownKey, allocator<KnownKey>> {
    #[inline]
    pub unsafe fn from_initializer_list_known_key(__il: initializer_list<KnownKey>) -> Self {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        Self::__init_with_size_ptr::<25>(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }
}

impl vector<OptionKey, allocator<OptionKey>> {
    #[inline]
    pub unsafe fn from_initializer_list_option_key(__il: initializer_list<OptionKey>) -> Self {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        Self::__init_with_size_ptr::<57>(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }
}

impl vector<NativeFunction, allocator<NativeFunction>> {
    #[inline]
    pub unsafe fn assign_initializer_list_native_function(
        this: *mut Self,
        __il: initializer_list<NativeFunction>,
    ) -> *mut Self {
        Self::assign_first_ptr_3::<21>(this, __il.begin(), __il.end());
        this
    }
}

impl vector<u32, allocator<u32>> {
    #[inline]
    pub unsafe fn assign_initializer_list_u32(this: *mut Self, __il: initializer_list<u32>) -> *mut Self {
        Self::assign_first_u32(this, __il.begin(), __il.end());
        this
    }

    #[inline]
    pub unsafe fn assign_first_u32(this: *mut Self, __first: *const u32, __last: *const u32) {
        Self::__assign_with_size_u32(this, __first, __last, distance(__first, __last));
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_u32(
        this: *mut Self,
        __position: __wrap_iter<*const u32>,
        __first: __wrap_iter<*mut u32>,
        __last: __wrap_iter<*mut u32>,
    ) -> __wrap_iter<*mut u32> {
        Self::__insert_with_size_u32(this, __position, __first, __last, distance_2(__first, __last))
    }

    #[inline]
    pub unsafe fn assign_value_u32(this: *mut Self, __x: *const Self) -> *mut Self {
        if this as *const Self != __x {
            Self::assign_first_u32(
                this,
                __vector_layout::__begin_ptr(&raw const (*__x).__layout),
                __vector_layout::__end_ptr(&raw const (*__x).__layout),
            );
        }
        this
    }

    // The `_Iterator` in `*_with_size` functions can be input-only only if called from `*_range` (since C++23).
    // Otherwise, `_Iterator` is a forward iterator.

    #[inline]
    pub unsafe fn __assign_with_size_u32(this: *mut Self, __first: *const u32, __last: *const u32, __n: isize) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size_u32(this);
            if new_size > size {
                let mid =
                    __copy_n_2(__first, size as isize, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout))
                        .__in;
                Self::__construct_at_end_first(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy::<_, _, *const u32>(
                    __first,
                    __last,
                    __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout),
                )
                .__out;
                Self::__destruct_at_end(this, m);
            }
        } else {
            Self::__vdeallocate(this);
            Self::__vallocate(this, Self::__recommend(this, new_size));
            Self::__construct_at_end_first(this, __first, __last, new_size);
        }
    }

    #[inline]
    pub unsafe fn __insert_with_size_u32(
        this: *mut Self,
        __position: __wrap_iter<*const u32>,
        __first: __wrap_iter<*mut u32>,
        __last: __wrap_iter<*mut u32>,
        __n: isize,
    ) -> __wrap_iter<*mut u32> {
        let mut p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next(__first, dx);
                    Self::__construct_at_end_first(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_3(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_3(this, __first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<u32>,
                    v = __split_buffer::new(
                        Self::__recommend(this, Self::size_u32(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::__construct_at_end_with_size_wrap_iter_2(&raw mut v, __first, __n as usize);
                p = __vector_layout::__relocate_with_pivot(&raw mut (*this).__layout, &raw mut v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector<string, allocator<string>> {
    #[inline]
    pub unsafe fn assign_first_string_view(
        this: *mut Self,
        __first: __wrap_iter<*const string_view>,
        __last: __wrap_iter<*const string_view>,
    ) {
        Self::__assign_with_size_string_view(this, __first, __last, distance_2(__first, __last));
    }

    #[inline]
    pub unsafe fn front_string(this: *const Self) -> *const string {
        rt::check!(
            !Self::empty_string(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:439: libc++ Hardening assertion !empty() failed: front() called on an empty vector\n"
                    .as_ptr()
            )
        );
        __vector_layout::__begin_ptr(&raw const (*this).__layout)
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_string(
        this: *mut Self,
        __position: __wrap_iter<*const string>,
        __first: __wrap_iter<*const string>,
        __last: __wrap_iter<*const string>,
    ) -> __wrap_iter<*mut string> {
        Self::__insert_with_size_string(this, __position, __first, __last, distance_2(__first, __last))
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_string_2(
        this: *mut Self,
        __position: __wrap_iter<*const string>,
        __first: __wrap_iter<*mut string>,
        __last: __wrap_iter<*mut string>,
    ) -> __wrap_iter<*mut string> {
        Self::__insert_with_size_string_2(this, __position, __first, __last, distance_2(__first, __last))
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_string_basic_string_string(
        this: *mut Self,
        __first: __wrap_iter<*mut string>,
        __last: __wrap_iter<*mut string>,
        __n: usize,
    ) {
        rt::scoped!(
            VectorConstructTransactionStringAllocator,
            tx = VectorConstructTransactionStringAllocator::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy_string(
            __vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline]
    pub unsafe fn __assign_with_size_string_view(
        this: *mut Self,
        __first: __wrap_iter<*const string_view>,
        __last: __wrap_iter<*const string_view>,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size_string(this);
            if new_size > size {
                let mid =
                    __copy_n(__first, size as isize, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)).__in;
                Self::__construct_at_end_first_7(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = algorithm::__copy(__first, __last, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout))
                    .__out;
                Self::__destruct_at_end_ptr(this, m);
            }
        } else {
            Self::__vdeallocate_2(this);
            Self::__vallocate(this, Self::__recommend(this, new_size));
            Self::__construct_at_end_first_7(this, __first, __last, new_size);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_basic_string_string_allocator_2(this: *mut Self) -> *mut string {
        rt::scoped!(
            __split_buffer<string>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size_string(this).wrapping_add(1)),
                Self::size_string(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<string>>::construct(*__vector_layout::__alloc_mut(&raw mut (*this).__layout), end);
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_str(this: *mut Self, __args: *mut *const i8) -> *mut string {
        rt::scoped!(
            __split_buffer<string>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size_string(this).wrapping_add(1)),
                Self::size_string(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg_string_string(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_view(this: *mut Self, __args: *const string_view) -> *mut string {
        rt::scoped!(
            __split_buffer<string>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size_string(this).wrapping_add(1)),
                Self::size_string(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg_string_allocator_ref(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_basic_string_string_allocator_2(this: *mut Self) -> *mut string {
        if Self::size_string(this) != Self::capacity(this) {
            allocator_traits::<allocator<string>>::construct(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string_basic_string_string_allocator_2(this);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_str(this: *mut Self, __args: *mut *const i8) -> *mut string {
        if Self::size_string(this) != Self::capacity(this) {
            allocator_traits::construct_with_arg_string_string(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                *__args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_str(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_string_view(this: *mut Self, __args: *const string_view) -> *mut string {
        if Self::size_string(this) != Self::capacity(this) {
            allocator_traits::construct_with_arg_string_allocator_ref(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                *__args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string_view(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn __insert_with_size_string(
        this: *mut Self,
        __position: __wrap_iter<*const string>,
        __first: __wrap_iter<*const string>,
        __last: __wrap_iter<*const string>,
        __n: isize,
    ) -> __wrap_iter<*mut string> {
        let mut p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next(__first, dx);
                    Self::__construct_at_end_first_2(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_2(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_2::<_, _, __unwrap_iter_impl<__wrap_iter<*const string>>>(
                            this, __first, dx, p,
                        );
                    }
                } else {
                    Self::__move_range_2(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_2::<_, _, __unwrap_iter_impl<__wrap_iter<*const string>>>(
                        this, __first, __n, p,
                    );
                }
            } else {
                rt::scoped!(
                    __split_buffer<string>,
                    v = __split_buffer::new(
                        Self::__recommend(this, Self::size_string(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::__construct_at_end_with_size_wrap_iter_4(&raw mut v, __first, __n as usize);
                p = __vector_layout::__relocate_with_pivot(&raw mut (*this).__layout, &raw mut v, p);
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_string_2(
        this: *mut Self,
        __position: __wrap_iter<*const string>,
        __first: __wrap_iter<*mut string>,
        __last: __wrap_iter<*mut string>,
        __n: isize,
    ) -> __wrap_iter<*mut string> {
        let mut p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next(__first, dx);
                    Self::__construct_at_end_first_string_basic_string_string(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range_2(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_2::<_, _, __unwrap_iter_impl<__wrap_iter<*mut string>>>(
                            this, __first, dx, p,
                        );
                    }
                } else {
                    Self::__move_range_2(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_2::<_, _, __unwrap_iter_impl<__wrap_iter<*mut string>>>(
                        this, __first, __n, p,
                    );
                }
            } else {
                rt::scoped!(
                    __split_buffer<string>,
                    v = __split_buffer::new(
                        Self::__recommend(this, Self::size_string(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<string>::__construct_at_end_with_size_string_wrap_iter(
                    &raw mut v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout::__relocate_with_pivot(&raw mut (*this).__layout, &raw mut v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector<DiscoveredApi, allocator<DiscoveredApi>> {
    ///
    /// [vector.capacity], capacity
    #[inline]
    pub unsafe fn size_discovered_api(this: *const Self) -> usize {
        __vector_layout::__size(&raw const (*this).__layout)
    }

    #[inline]
    pub unsafe fn index_discovered_api(this: *const Self, __n: usize) -> *const DiscoveredApi {
        rt::check!(
            __n < Self::size_discovered_api(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:420: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout::__begin_ptr(&raw const (*this).__layout).add(__n)
    }

    #[inline]
    pub unsafe fn push_back_discovered_api(this: *mut Self, __x: *mut DiscoveredApi) {
        Self::emplace_back_discovered_api(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_discovered_api(
        this: *mut Self,
        __args: *mut DiscoveredApi,
    ) -> *mut DiscoveredApi {
        rt::scoped!(
            __split_buffer<DiscoveredApi>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size_discovered_api(this).wrapping_add(1)),
                Self::size_discovered_api(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg(*__vector_layout::__alloc_mut(&raw mut (*this).__layout), end, __args);
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_discovered_api(this: *mut Self, __args: *mut DiscoveredApi) -> *mut DiscoveredApi {
        if Self::size_discovered_api(this) != Self::capacity(this) {
            allocator_traits::construct_with_arg(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_discovered_api(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorStringPairString {
    ///
    /// [vector.modifiers], modifiers
    #[inline]
    pub unsafe fn push_back_copy_string_pair(this: *mut Self, __x: *const pair<string, string>) {
        Self::emplace_back_string_pair_string(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_pair_string(
        this: *mut Self,
        __args: *const pair<string, string>,
    ) -> *mut pair<string, string> {
        rt::scoped!(
            __split_buffer<pair<string, string>>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutStringPairString::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutStringPairString::end(&raw mut v.base);
        allocator_traits::construct_string_pair(
            *VectorLayoutStringPairString::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutStringPairString::__set_sentinel(&raw mut v.base, end);
        VectorLayoutStringPairString::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_pair_string(
        this: *mut Self,
        __args: *const pair<string, string>,
    ) -> *mut pair<string, string> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_string_pair(
                *VectorLayoutStringPairString::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutStringPairString::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutStringPairString::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string_pair_string(this, __args);
        }
        VectorLayoutStringPairString::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<usize, allocator<usize>> {
    #[inline]
    pub unsafe fn insert_copy_usize(
        this: *mut Self,
        __position: __wrap_iter<*const usize>,
        __x: *const usize,
    ) -> __wrap_iter<*mut usize> {
        Self::emplace::<SplitBufferUsize>(this, __position, __x)
    }
}

impl rt::Destroy for vector<GenReturnOverrideAccessor, allocator<GenReturnOverrideAccessor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<GenReturnOverrideAccessor, allocator<GenReturnOverrideAccessor>>) {
        vector::destroy(this)
    }
}

impl rt::Destroy for vector<BooleanMethodCallCandidate, allocator<BooleanMethodCallCandidate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BooleanMethodCallCandidate, allocator<BooleanMethodCallCandidate>>) {
        vector::destroy(this)
    }
}

impl rt::Destroy for vector<GenReturnOverrideReceiver, allocator<GenReturnOverrideReceiver>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<GenReturnOverrideReceiver, allocator<GenReturnOverrideReceiver>>) {
        vector::destroy(this)
    }
}

impl rt::Destroy for vector<*const ViewInfo, allocator<*const ViewInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const ViewInfo, allocator<*const ViewInfo>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<*const BuiltinGlobal, allocator<*const BuiltinGlobal>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const BuiltinGlobal, allocator<*const BuiltinGlobal>>) {
        vector::destroy(this)
    }
}

impl rt::Destroy for vector<*const Component, allocator<*const Component>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const Component, allocator<*const Component>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<*const KnownKey, allocator<*const KnownKey>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const KnownKey, allocator<*const KnownKey>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<*const PrivateName, allocator<*const PrivateName>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const PrivateName, allocator<*const PrivateName>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<*const Tunable, allocator<*const Tunable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const Tunable, allocator<*const Tunable>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<*const Variable, allocator<*const Variable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const Variable, allocator<*const Variable>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<ExpressionSimplifierSlot, allocator<ExpressionSimplifierSlot>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ExpressionSimplifierSlot, allocator<ExpressionSimplifierSlot>>) {
        vector::destroy(this)
    }
}

impl rt::Destroy for vector<*mut FakeComponent, allocator<*mut FakeComponent>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut FakeComponent, allocator<*mut FakeComponent>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<HostObject, allocator<HostObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<HostObject, allocator<HostObject>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<Param, allocator<Param>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Param, allocator<Param>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<ViewInfo, allocator<ViewInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ViewInfo, allocator<ViewInfo>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<AmplifyStrategyInfo, allocator<AmplifyStrategyInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<AmplifyStrategyInfo, allocator<AmplifyStrategyInfo>>) {
        vector::destroy_2(this)
    }
}

impl rt::Destroy for vector<ApiGenerator, allocator<ApiGenerator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ApiGenerator, allocator<ApiGenerator>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<ArgSpec, allocator<ArgSpec>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ArgSpec, allocator<ArgSpec>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<MemberSlot, allocator<MemberSlot>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MemberSlot, allocator<MemberSlot>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<BuilderSlot, allocator<BuilderSlot>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BuilderSlot, allocator<BuilderSlot>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<BuiltinFunction, allocator<BuiltinFunction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BuiltinFunction, allocator<BuiltinFunction>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<ExploreProbe, allocator<ExploreProbe>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ExploreProbe, allocator<ExploreProbe>>) { vector::destroy_2(this) }
}

impl rt::Destroy for vector<GenContext, allocator<GenContext>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<GenContext, allocator<GenContext>>) { vector::destroy_2(this) }
}

impl rt::Destroy for vector<*mut Generator, allocator<*mut Generator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Generator, allocator<*mut Generator>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<KnownKey, allocator<KnownKey>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<KnownKey, allocator<KnownKey>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<*mut Mutator, allocator<*mut Mutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Mutator, allocator<*mut Mutator>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<OptionKey, allocator<OptionKey>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<OptionKey, allocator<OptionKey>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<ParamSpec, allocator<ParamSpec>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ParamSpec, allocator<ParamSpec>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<PrivateName, allocator<PrivateName>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PrivateName, allocator<PrivateName>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<*mut Reducer, allocator<*mut Reducer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Reducer, allocator<*mut Reducer>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<ShapesGenerator, allocator<ShapesGenerator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ShapesGenerator, allocator<ShapesGenerator>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<Variable, allocator<Variable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Variable, allocator<Variable>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<*mut Binding, allocator<*mut Binding>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Binding, allocator<*mut Binding>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<*mut Expression, allocator<*mut Expression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Expression, allocator<*mut Expression>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<*mut Node, allocator<*mut Node>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Node, allocator<*mut Node>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<*mut Statement, allocator<*mut Statement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Statement, allocator<*mut Statement>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<*mut SwitchCase, allocator<*mut SwitchCase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut SwitchCase, allocator<*mut SwitchCase>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<*mut VariableDeclarator, allocator<*mut VariableDeclarator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>) {
        vector::destroy(this)
    }
}

impl rt::Destroy for VectorBuiltinGlobal {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBuiltinGlobal) { VectorBuiltinGlobal::destroy(this) }
}

impl rt::Destroy for VectorBuilderSlot {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBuilderSlot) { VectorBuilderSlot::destroy(this) }
}

impl rt::Destroy for VectorStringViewBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringViewBool) { VectorStringViewBool::destroy(this) }
}

impl rt::Destroy for VectorStringViewI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringViewI32) { VectorStringViewI32::destroy(this) }
}

impl rt::Destroy for VectorStringViewExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringViewExpression) { VectorStringViewExpression::destroy(this) }
}

impl rt::Destroy for VectorU32PairF64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU32PairF64) { VectorU32PairF64::destroy(this) }
}

impl rt::Destroy for vector<ProgramPtr, allocator<ProgramPtr>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ProgramPtr, allocator<ProgramPtr>>) { vector::destroy_2(this) }
}

impl rt::Destroy for vector<thread, allocator<thread>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<thread, allocator<thread>>) {
        vector::<thread, allocator<thread>>::destroy_thread(this)
    }
}

impl rt::Destroy for VectorReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorReducer) { VectorReducer::destroy_2(this) }
}

impl rt::Destroy for VectorStatementPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStatementPtr) { VectorStatementPtr::destroy(this) }
}

impl rt::Destroy for VectorStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStatement) { VectorStatement::destroy_2(this) }
}

impl rt::Destroy for VectorUsizeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizeVector) { VectorUsizeVector::destroy_2(this) }
}

impl vector<JsonValue, allocator<JsonValue>> {
    #[inline]
    pub unsafe fn assign_value_json_value(this: *mut Self, __x: *const Self) -> *mut Self {
        if this as *const Self != __x {
            Self::assign_first_ptr_2(
                this,
                __vector_layout::__begin_ptr(&raw const (*__x).__layout),
                __vector_layout::__end_ptr(&raw const (*__x).__layout),
            );
        }
        this
    }
}

impl vector<thread, allocator<thread>> {
    #[inline]
    pub unsafe fn reserve_thread(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::scoped!(
                __split_buffer<thread>,
                v = __split_buffer::new(
                    __n,
                    Self::size(this),
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __vector_layout::<thread, allocator<thread>>::__relocate_thread(&raw mut (*this).__layout, &raw mut v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_run_closure(this: *mut Self, __args: *mut HarnessRunClosure) -> *mut thread {
        rt::scoped!(
            __split_buffer<thread>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<thread>>::construct_thread(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<thread, allocator<thread>>::__relocate_thread(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_run_closure(this: *mut Self, __args: *mut HarnessRunClosure) -> *mut thread {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<thread>>::construct_thread(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_run_closure(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorStringPairJsonValue {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_basic_string_json_value(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut JsonValue,
    ) -> *mut pair<string, JsonValue> {
        rt::scoped!(
            __split_buffer<pair<string, JsonValue>>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutStringPairJsonValue::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutStringPairJsonValue::end(&raw mut v.base);
        allocator_traits::<allocator<pair<string, JsonValue>>>::construct_with_2_args::<
            pair<string, JsonValue>,
            string,
            JsonValue,
            allocator<pair<string, JsonValue>>,
            *mut string,
            *mut JsonValue,
        >(*VectorLayoutStringPairJsonValue::__alloc_mut(&raw mut (*this).__layout), end, __args, __args_2);
        end = end.add(1);
        SplitBufferSizeLayoutStringPairJsonValue::__set_sentinel(&raw mut v.base, end);
        VectorLayoutStringPairJsonValue::__relocate_pair(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_basic_string_json_value(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut JsonValue,
    ) -> *mut pair<string, JsonValue> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair<string, JsonValue>>>::construct_with_2_args::<
                pair<string, JsonValue>,
                string,
                JsonValue,
                allocator<pair<string, JsonValue>>,
                *mut string,
                *mut JsonValue,
            >(
                *VectorLayoutStringPairJsonValue::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutStringPairJsonValue::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                __args_2,
            );
            VectorLayoutStringPairJsonValue::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string_basic_string_json_value(this, __args, __args_2);
        }
        VectorLayoutStringPairJsonValue::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorStatement {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_statement(
        this: *mut Self,
        __args: *mut vector<*mut Statement, allocator<*mut Statement>>,
    ) -> *mut vector<*mut Statement, allocator<*mut Statement>> {
        rt::scoped!(
            __split_buffer<vector<*mut Statement, allocator<*mut Statement>>>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutStatement::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutStatementAllocator::end(&raw mut v.base);
        AllocatorTraitsStatementPtr::construct_statement(
            *VectorLayoutStatement::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutStatementAllocator::__set_sentinel(&raw mut v.base, end);
        VectorLayoutStatement::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_statement(
        this: *mut Self,
        __args: *mut vector<*mut Statement, allocator<*mut Statement>>,
    ) -> *mut vector<*mut Statement, allocator<*mut Statement>> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsStatementPtr::construct_statement(
                *VectorLayoutStatement::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutStatement::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutStatement::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_statement(this, __args);
        }
        VectorLayoutStatement::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorBool {
    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> __bit_iterator<Self, false, *mut usize> {
        Self::__make_iter_mut(this, 0)
    }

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
                rt::scoped!(Self, v = Self::with_bool(Self::get_allocator(this)));
                Self::reserve(&raw mut v, Self::__recommend(this, __n));
                v.__size = __n;
                Self::swap(this, &raw mut v);
            }
            fill_n(Self::begin_mut(this), __n, __x);
        }
    }
}
