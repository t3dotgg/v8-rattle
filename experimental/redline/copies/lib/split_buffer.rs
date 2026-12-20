// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__split_buffer

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::copies::lib::memory::__uninitialized_allocator_relocate;
use crate::experimental::redline::core_::builder::{BuilderSlot, JsType, KnownKey, MemberSlot, PrivateName, Variable};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{
    BuiltinFunction, BuiltinGlobal, BuiltinType, DiscoveredApi, DiscoveredMember, DiscoveredSignatureEntry, EnumList,
    OptionsBag,
};
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::corpus::corpus::RarityStateEntry;
use crate::experimental::redline::engine::amplifier::Rule;
use crate::experimental::redline::engine::fuzzer::TargetFlagEntry;
use crate::experimental::redline::engine::stages::CaptureTrigger;
use crate::experimental::redline::exec::coverage::{CoverageMapRegion, WatchRun};
use crate::experimental::redline::fast::arena::{ArenaDestructor, ArenaSegment};
use crate::experimental::redline::fast::ast::{
    Expression, Identifier, Node, Statement, SwitchCase, TemplateElement, VariableDeclarator,
};
use crate::experimental::redline::fast::parser::ParserFunctionState;
use crate::experimental::redline::fast::printer::NodeSpan;
use crate::experimental::redline::fast::scope::{AnnexBFunction, Binding, PendingReference, Scope};
use crate::experimental::redline::generators::api_generators::{HostObject, Param};
use crate::experimental::redline::generators::codegen::BooleanMethodCallCandidate;
use crate::experimental::redline::generators::generator::{GenContext, Generator};
use crate::experimental::redline::generators::generators::{GenReturnOverrideAccessor, GenReturnOverrideReceiver};
use crate::experimental::redline::generators::members::ClassMemberPlanMember;
use crate::experimental::redline::generators::values_generators::ViewInfo;
use crate::experimental::redline::generators::wasm_module::{WasmBuilderGlobal, WasmSignature};
use crate::experimental::redline::minimizer::minimizer::{ExpressionSimplifierSlot, Reducer};
use crate::experimental::redline::mutators::explore::{ExploreArg, ExploreProbe};
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::experimental::redline::mutators::probing::Hit;
use crate::lib::algorithm::move_;
use crate::lib::iterator::{__wrap_iter, distance, move_iterator};
use crate::lib::memory::{
    AllocatorTraitsStringBasicString, UniquePtrGenerator, UniquePtrMutator, UniquePtrReducer, UniquePtrWorker,
    allocator, allocator_traits,
};
use crate::lib::split_buffer::{
    SplitBufferBuilderSlot, SplitBufferBuiltinGlobal, SplitBufferConstructTransactionArgSpec,
    SplitBufferConstructTransactionBindingSplitBufferPointerLayout,
    SplitBufferConstructTransactionBindingSplitBufferSizeLayout, SplitBufferConstructTransactionExpression,
    SplitBufferConstructTransactionJsType, SplitBufferConstructTransactionNodePtrAllocator,
    SplitBufferConstructTransactionScopeSplitBufferPointerLayout,
    SplitBufferConstructTransactionScopeSplitBufferSizeLayout, SplitBufferConstructTransactionStatement,
    SplitBufferConstructTransactionStringAllocator, SplitBufferConstructTransactionSwitchCase,
    SplitBufferConstructTransactionUsizeAllocator, SplitBufferConstructTransactionVariable,
    SplitBufferConstructTransactionVariableDeclarator, SplitBufferProgramPtr, SplitBufferPtrAllocator,
    SplitBufferSizeLayoutBinding, SplitBufferSizeLayoutExpressionPtrAllocator, SplitBufferSizeLayoutJsType,
    SplitBufferSizeLayoutNodePtrAllocator, SplitBufferSizeLayoutScopePtrAllocator,
    SplitBufferSizeLayoutStatementPtrAllocator, SplitBufferSizeLayoutStringAllocator, SplitBufferSizeLayoutSwitchCase,
    SplitBufferSizeLayoutThread, SplitBufferSizeLayoutVariableAllocator, SplitBufferSizeLayoutVariableDeclarator,
    SplitBufferU32PairAllocatorF64, SplitBufferUsizeAllocator, __split_buffer, __split_buffer_pointer_layout,
    __split_buffer_size_layout,
};
use crate::lib::string::basic_string;
use crate::lib::thread::thread;
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{
    PairStringBasicStringJsonValue, PairStringViewBasicStringViewBool, PairStringViewBasicStringViewConstI32,
    PairStringViewBasicStringViewExpression,
};
use crate::lib::vector::{
    VectorArgSpec, VectorElementOfImplCorpusTypeAllocator, VectorExpressionPtrAllocator, VectorStatementPtrAllocator,
};

impl SplitBufferSizeLayoutThread {
    /// Relocates the objects in the range `[__first, __first + __n)` to the front of the buffer, then
    /// swaps `__first`, `__n`, and `__capacity` with `__begin_`, `__size_`, and `__capacity_`,
    /// respectively.
    ///
    /// Precondition: `__front_spare() == __n`.
    /// Exceptions: This function has a strong exception guarantee.
    #[inline]
    pub unsafe fn __relocate_thread(
        this: *mut Self,
        __first: *mut *mut thread,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate(
            &raw mut (*this).__front_cap as *mut allocator<thread>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }
}

impl rt::Destroy for SplitBufferConstructTransactionJsType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionJsType) {
        SplitBufferConstructTransactionJsType::destroy::<SplitBufferSizeLayoutJsType>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionVariable {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionVariable) {
        SplitBufferConstructTransactionVariable::destroy::<SplitBufferSizeLayoutVariableAllocator>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionBindingSplitBufferPointerLayout {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionBindingSplitBufferPointerLayout) {
        SplitBufferConstructTransactionBindingSplitBufferPointerLayout::destroy::<
            __split_buffer_pointer_layout<*mut Binding>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionBindingSplitBufferSizeLayout {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionBindingSplitBufferSizeLayout) {
        SplitBufferConstructTransactionBindingSplitBufferSizeLayout::destroy::<SplitBufferSizeLayoutBinding>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionExpression) {
        SplitBufferConstructTransactionExpression::destroy::<SplitBufferSizeLayoutExpressionPtrAllocator>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionNodePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionNodePtrAllocator) {
        SplitBufferConstructTransactionNodePtrAllocator::destroy::<SplitBufferSizeLayoutNodePtrAllocator>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionScopeSplitBufferPointerLayout {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionScopeSplitBufferPointerLayout) {
        SplitBufferConstructTransactionScopeSplitBufferPointerLayout::destroy::<__split_buffer_pointer_layout<*mut Scope>>(
            this,
        )
    }
}

impl rt::Destroy for SplitBufferConstructTransactionScopeSplitBufferSizeLayout {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionScopeSplitBufferSizeLayout) {
        SplitBufferConstructTransactionScopeSplitBufferSizeLayout::destroy::<SplitBufferSizeLayoutScopePtrAllocator>(
            this,
        )
    }
}

impl rt::Destroy for SplitBufferConstructTransactionStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionStatement) {
        SplitBufferConstructTransactionStatement::destroy::<SplitBufferSizeLayoutStatementPtrAllocator>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSwitchCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSwitchCase) {
        SplitBufferConstructTransactionSwitchCase::destroy::<SplitBufferSizeLayoutSwitchCase>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionVariableDeclarator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionVariableDeclarator) {
        SplitBufferConstructTransactionVariableDeclarator::destroy::<SplitBufferSizeLayoutVariableDeclarator>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionArgSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionArgSpec) {
        SplitBufferConstructTransactionArgSpec::destroy::<__split_buffer_pointer_layout<*mut VectorArgSpec>>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionUsizeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionUsizeAllocator) {
        SplitBufferConstructTransactionUsizeAllocator::destroy::<
            __split_buffer_size_layout<SplitBufferUsizeAllocator, usize>,
        >(this)
    }
}

impl __split_buffer<thread> {
    #[inline]
    pub unsafe fn clear_thread(this: *mut Self) {
        Self::__destruct_at_end_thread(
            this,
            SplitBufferSizeLayoutThread::begin(this as *mut SplitBufferSizeLayoutThread),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_thread(this: *mut Self, __new_last: *mut thread) {
        Self::__destruct_at_end_with_false_type_thread(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_thread(
        this: *mut Self,
        __new_last: *mut thread,
        p2: integral_constant<bool>,
    ) {
        let mut end = SplitBufferSizeLayoutThread::end(this as *mut SplitBufferSizeLayoutThread);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<thread>>::destroy_thread(
                *SplitBufferSizeLayoutThread::__get_allocator(this as *mut SplitBufferSizeLayoutThread),
                end,
            );
        }
        SplitBufferSizeLayoutThread::__set_sentinel(this as *mut SplitBufferSizeLayoutThread, end);
    }

    #[inline]
    pub unsafe fn destroy_thread(this: *mut Self) {
        Self::clear_thread(this);
        if !SplitBufferSizeLayoutThread::__front_cap(this as *mut SplitBufferSizeLayoutThread).is_null() {
            allocator_traits::<allocator<thread>>::deallocate::<thread>(
                SplitBufferSizeLayoutThread::__get_allocator(this as *mut SplitBufferSizeLayoutThread),
                SplitBufferSizeLayoutThread::__front_cap(this as *mut SplitBufferSizeLayoutThread),
                SplitBufferSizeLayoutThread::capacity(this as *const SplitBufferSizeLayoutThread),
            );
        }
    }
}

/// `__split_buffer` is a contiguous array data structure. It may hold spare capacity at both ends of
/// the sequence. This allows for a `__split_buffer` to grow from both the front and the back without
/// relocating its contents until it runs out of room. This characteristic sets it apart from
/// `std::vector`, which only holds spare capacity at its end. As such, `__split_buffer` is useful
/// for implementing both `std::vector` and `std::deque`.
///
/// The sequence is stored as a contiguous chunk of memory delimited by the following "pointers" (`o` denotes
/// uninitialized memory and `x` denotes a valid object):
///
///     |oooooooooooooooooooxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxoooooooooooooooooooooooo|
///      ^                  ^                                    ^                       ^
///  __front_cap_        __begin_                              __end_               __back_cap_
///
/// The range [__front_cap_, __begin_) contains uninitialized memory. It is referred to as the "front spare capacity".
/// The range [__begin_, __end_) contains valid objects. It is referred to as the "valid range".
/// The range [__end_, __back_cap_) contains uninitialized memory. It is referred to as the "back spare capacity".
///
/// The layout of `__split_buffer` is determined by the `_Layout` template template parameter. This
/// `_Layout` allows the above pointers to be stored as different representations, such as integer
/// offsets. A layout class template must provide the following interface:
///
///    template<class _Tp, class _Allocator, class _Layout>
///    class __layout {
///    protected:
///      using value_type                     = _Tp;
///      using allocator_type                 = _Allocator;
///      using __alloc_traits                 = allocator_traits<allocator_type>;
///      using reference                      = value_type&;
///      using const_reference                = const value_type&;
///      using size_type                      = typename __alloc_traits::size_type;
///      using difference_type                = typename __alloc_traits::difference_type;
///      using pointer                        = typename __alloc_traits::pointer;
///      using const_pointer                  = typename __alloc_traits::const_pointer;
///      using iterator                       = pointer;
///      using const_iterator                 = const_pointer;
///      using __sentinel_type                = /* type that represents the layout's sentinel */;
///
///    public:
///      __layout() = default;
///      explicit __layout(const allocator_type&);
///
///      pointer __front_cap();
///      const_pointer __front_cap() const;
///
///      pointer begin();
///      const_pointer begin() const;
///
///      pointer end();
///      pointer end() const;
///
///      size_type size() const;
///      bool empty() const;
///      size_type capacity() const;
///
///      allocator_type& __get_allocator();
///      allocator_type const& __get_allocator() const;
///
///      __sentinel_type __raw_sentinel() const;
///      __sentinel_type __raw_capacity() const;
///
///      void __set_data(pointer);
///      void __set_valid_range(pointer __begin, pointer __end);
///      void __set_valid_range(pointer __begin, size_type __size);
///      void __set_sentinel(pointer __end);
///      void __set_sentinel(size_type __size);
///
///      void __set_capacity(size_type __capacity);
///      void __set_capacity(pointer __capacity);
///
///      size_type __front_spare() const;
///      size_type __back_spare() const;
///
///      reference back();
///      const_reference back() const;
///
///      template<class _OtherLayout>
///      void __swap_without_allocator(_OtherLayout&);
///      void swap(__layout&);
///
///      void __reset();
///      void __copy_without_alloc(__layout const&);
///    };
///
impl rt::Destroy for __split_buffer<GenReturnOverrideAccessor> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<GenReturnOverrideAccessor>) {
        __split_buffer::<GenReturnOverrideAccessor>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<BooleanMethodCallCandidate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BooleanMethodCallCandidate>) {
        __split_buffer::<BooleanMethodCallCandidate>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<GenReturnOverrideReceiver> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<GenReturnOverrideReceiver>) {
        __split_buffer::<GenReturnOverrideReceiver>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*const ViewInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const ViewInfo>) { __split_buffer::<*const ViewInfo>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*const BuiltinGlobal> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const BuiltinGlobal>) {
        __split_buffer::<*const BuiltinGlobal>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*const Component> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const Component>) { __split_buffer::<*const Component>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*const KnownKey> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const KnownKey>) { __split_buffer::<*const KnownKey>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*const PrivateName> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const PrivateName>) {
        __split_buffer::<*const PrivateName>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*const Program> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const Program>) { __split_buffer::<*const Program>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*const Variable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const Variable>) { __split_buffer::<*const Variable>::destroy(this) }
}

impl rt::Destroy for __split_buffer<ExpressionSimplifierSlot> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ExpressionSimplifierSlot>) {
        __split_buffer::<ExpressionSimplifierSlot>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Hit> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Hit>) { __split_buffer::<Hit>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<HostObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<HostObject>) { __split_buffer::<HostObject>::destroy(this) }
}

impl rt::Destroy for __split_buffer<Param> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Param>) { __split_buffer::<Param>::destroy(this) }
}

impl rt::Destroy for __split_buffer<RarityStateEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<RarityStateEntry>) { __split_buffer::<RarityStateEntry>::destroy(this) }
}

impl rt::Destroy for __split_buffer<Rule> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Rule>) { __split_buffer::<Rule>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<ViewInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ViewInfo>) { __split_buffer::<ViewInfo>::destroy(this) }
}

impl rt::Destroy for __split_buffer<WasmBuilderGlobal> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmBuilderGlobal>) {
        __split_buffer::<WasmBuilderGlobal>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<MemberSlot> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MemberSlot>) { __split_buffer::<MemberSlot>::destroy(this) }
}

impl rt::Destroy for __split_buffer<BuilderSlot> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BuilderSlot>) { __split_buffer::<BuilderSlot>::destroy(this) }
}

impl rt::Destroy for __split_buffer<BuiltinFunction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BuiltinFunction>) { __split_buffer::<BuiltinFunction>::destroy(this) }
}

impl rt::Destroy for __split_buffer<BuiltinGlobal> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BuiltinGlobal>) {
        __split_buffer::<BuiltinGlobal>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<BuiltinType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BuiltinType>) { __split_buffer::<BuiltinType>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<CaptureTrigger> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CaptureTrigger>) { __split_buffer::<CaptureTrigger>::destroy(this) }
}

impl rt::Destroy for __split_buffer<ClassMemberPlanMember> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ClassMemberPlanMember>) {
        __split_buffer::<ClassMemberPlanMember>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<CoverageMapRegion> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CoverageMapRegion>) {
        __split_buffer::<CoverageMapRegion>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<WatchRun> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WatchRun>) { __split_buffer::<WatchRun>::destroy(this) }
}

impl rt::Destroy for __split_buffer<DiscoveredApi> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DiscoveredApi>) {
        __split_buffer::<DiscoveredApi>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<DiscoveredMember> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DiscoveredMember>) { __split_buffer::<DiscoveredMember>::destroy(this) }
}

impl rt::Destroy for __split_buffer<EnumList> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EnumList>) { __split_buffer::<EnumList>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<DiscoveredSignatureEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DiscoveredSignatureEntry>) {
        __split_buffer::<DiscoveredSignatureEntry>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<ExploreArg> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ExploreArg>) { __split_buffer::<ExploreArg>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<ExploreProbe> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ExploreProbe>) { __split_buffer::<ExploreProbe>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<TargetFlagEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TargetFlagEntry>) {
        __split_buffer::<TargetFlagEntry>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<GenContext> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<GenContext>) { __split_buffer::<GenContext>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<*mut Generator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Generator>) { __split_buffer::<*mut Generator>::destroy(this) }
}

impl rt::Destroy for __split_buffer<JsType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<JsType>) { __split_buffer::<JsType>::destroy(this) }
}

impl rt::Destroy for __split_buffer<JsonValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<JsonValue>) { __split_buffer::<JsonValue>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<KnownKey> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<KnownKey>) { __split_buffer::<KnownKey>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut Mutator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Mutator>) { __split_buffer::<*mut Mutator>::destroy(this) }
}

impl rt::Destroy for __split_buffer<OptionsBag> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<OptionsBag>) { __split_buffer::<OptionsBag>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<PrivateName> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PrivateName>) { __split_buffer::<PrivateName>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut Reducer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Reducer>) { __split_buffer::<*mut Reducer>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut Tunable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Tunable>) { __split_buffer::<*mut Tunable>::destroy(this) }
}

impl rt::Destroy for __split_buffer<Variable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Variable>) { __split_buffer::<Variable>::destroy(this) }
}

impl rt::Destroy for __split_buffer<WasmSignature> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmSignature>) {
        __split_buffer::<WasmSignature>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<ArenaDestructor> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ArenaDestructor>) { __split_buffer::<ArenaDestructor>::destroy(this) }
}

impl rt::Destroy for __split_buffer<ArenaSegment> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ArenaSegment>) { __split_buffer::<ArenaSegment>::destroy(this) }
}

impl rt::Destroy for SplitBufferPtrAllocator<*mut Binding> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferPtrAllocator<*mut Binding>) {
        SplitBufferPtrAllocator::<*mut Binding>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut Binding> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Binding>) { __split_buffer::<*mut Binding>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut Expression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Expression>) { __split_buffer::<*mut Expression>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut Identifier> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Identifier>) { __split_buffer::<*mut Identifier>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Node>) { __split_buffer::<*mut Node>::destroy(this) }
}

impl rt::Destroy for __split_buffer<NodeSpan> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<NodeSpan>) { __split_buffer::<NodeSpan>::destroy(this) }
}

impl rt::Destroy for __split_buffer<ParserFunctionState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ParserFunctionState>) {
        __split_buffer::<ParserFunctionState>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferPtrAllocator<*mut Scope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferPtrAllocator<*mut Scope>) {
        SplitBufferPtrAllocator::<*mut Scope>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut Scope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Scope>) { __split_buffer::<*mut Scope>::destroy(this) }
}

impl rt::Destroy for __split_buffer<AnnexBFunction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<AnnexBFunction>) { __split_buffer::<AnnexBFunction>::destroy(this) }
}

impl rt::Destroy for __split_buffer<PendingReference> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PendingReference>) { __split_buffer::<PendingReference>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut Statement> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Statement>) { __split_buffer::<*mut Statement>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut SwitchCase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut SwitchCase>) { __split_buffer::<*mut SwitchCase>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut TemplateElement> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut TemplateElement>) {
        __split_buffer::<*mut TemplateElement>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut VariableDeclarator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut VariableDeclarator>) {
        __split_buffer::<*mut VariableDeclarator>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferBuiltinGlobal {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferBuiltinGlobal) { SplitBufferBuiltinGlobal::destroy(this) }
}

impl rt::Destroy for SplitBufferBuilderSlot {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferBuilderSlot) { SplitBufferBuilderSlot::destroy(this) }
}

impl rt::Destroy for __split_buffer<PairStringBasicStringJsonValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PairStringBasicStringJsonValue>) {
        __split_buffer::<PairStringBasicStringJsonValue>::destroy_5(this)
    }
}

impl rt::Destroy for __split_buffer<PairStringViewBasicStringViewBool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PairStringViewBasicStringViewBool>) {
        __split_buffer::<PairStringViewBasicStringViewBool>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<PairStringViewBasicStringViewConstI32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PairStringViewBasicStringViewConstI32>) {
        __split_buffer::<PairStringViewBasicStringViewConstI32>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<PairStringViewBasicStringViewExpression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PairStringViewBasicStringViewExpression>) {
        __split_buffer::<PairStringViewBasicStringViewExpression>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferU32PairAllocatorF64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferU32PairAllocatorF64) { SplitBufferU32PairAllocatorF64::destroy(this) }
}

impl rt::Destroy for SplitBufferProgramPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferProgramPtr) { SplitBufferProgramPtr::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<thread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<thread>) { __split_buffer::<thread>::destroy_thread(this) }
}

impl rt::Destroy for __split_buffer<UniquePtrGenerator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrGenerator>) {
        __split_buffer::<UniquePtrGenerator>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrMutator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrMutator>) {
        __split_buffer::<UniquePtrMutator>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrReducer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrReducer>) {
        __split_buffer::<UniquePtrReducer>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrWorker> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrWorker>) {
        __split_buffer::<UniquePtrWorker>::destroy_11(this)
    }
}

impl rt::Destroy for SplitBufferPtrAllocator<*mut VectorArgSpec> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferPtrAllocator<*mut VectorArgSpec>) {
        SplitBufferPtrAllocator::<*mut VectorArgSpec>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<VectorExpressionPtrAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VectorExpressionPtrAllocator>) {
        __split_buffer::<VectorExpressionPtrAllocator>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<*mut VectorStatementPtrAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut VectorStatementPtrAllocator>) {
        __split_buffer::<*mut VectorStatementPtrAllocator>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<VectorStatementPtrAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VectorStatementPtrAllocator>) {
        __split_buffer::<VectorStatementPtrAllocator>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<VectorElementOfImplCorpusTypeAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VectorElementOfImplCorpusTypeAllocator>) {
        __split_buffer::<VectorElementOfImplCorpusTypeAllocator>::destroy_2::<()>(this)
    }
}

impl SplitBufferUsizeAllocator {
    #[inline]
    pub unsafe fn __construct_at_end(
        this: *mut Self,
        __first: move_iterator<*mut usize>,
        __last: move_iterator<*mut usize>,
    ) {
        Self::__construct_at_end_with_size(
            this,
            __first,
            distance::<move_iterator<*mut usize>>(__first, __last) as usize,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size(this: *mut Self, mut __first: move_iterator<*mut usize>, __n: usize) {
        rt::scoped!(
            SplitBufferConstructTransactionUsizeAllocator,
            tx = SplitBufferConstructTransactionUsizeAllocator::new(
                this,
                __split_buffer_size_layout::<Self, usize>::end(this as *mut __split_buffer_size_layout<Self, usize>),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<usize>>::construct_ref_3::<allocator<usize>, usize>(
                *__split_buffer_size_layout::<Self, usize>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, usize>,
                ),
                tx.__pos,
                *move_iterator::<*mut usize>::deref(&raw const __first),
            );
            tx.__pos = tx.__pos.add(1);
            move_iterator::<*mut usize>::inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn emplace_back(this: *mut Self, __args: *const usize) {
        let mut end =
            __split_buffer_size_layout::<Self, usize>::end(this as *mut __split_buffer_size_layout<Self, usize>);
        if __split_buffer_size_layout::<Self, usize>::__back_spare(
            this as *const __split_buffer_size_layout<Self, usize>,
        ) == 0
        {
            if __split_buffer_size_layout::<Self, usize>::__front_spare(
                this as *const __split_buffer_size_layout<Self, usize>,
            ) > 0
            {
                let mut d = __split_buffer_size_layout::<Self, usize>::__front_spare(
                    this as *const __split_buffer_size_layout<Self, usize>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_::<*mut usize, *mut usize, 0>(
                    __split_buffer_size_layout::<Self, usize>::begin(
                        this as *mut __split_buffer_size_layout<Self, usize>,
                    ),
                    end,
                    __split_buffer_size_layout::<Self, usize>::begin(
                        this as *mut __split_buffer_size_layout<Self, usize>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::<Self, usize>::__set_valid_range(
                    this as *mut __split_buffer_size_layout<Self, usize>,
                    __split_buffer_size_layout::<Self, usize>::begin(
                        this as *mut __split_buffer_size_layout<Self, usize>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::<Self, usize>::capacity(
                        this as *const __split_buffer_size_layout<Self, usize>,
                    ))
                    .max(1);
                rt::object!(
                    t = Self::construct_2(
                        c,
                        c / 4,
                        *__split_buffer_size_layout::<Self, usize>::__get_allocator(
                            this as *mut __split_buffer_size_layout<Self, usize>
                        )
                    )
                );
                Self::__construct_at_end(
                    t,
                    move_iterator::<*mut usize>::new(__split_buffer_size_layout::<Self, usize>::begin(
                        this as *mut __split_buffer_size_layout<Self, usize>,
                    )),
                    move_iterator::<*mut usize>::new(end),
                );
                __split_buffer_size_layout::<Self, usize>::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<Self, usize>,
                    t as *mut __split_buffer_size_layout<Self, usize>,
                );
            }
        }
        allocator_traits::<allocator<usize>>::construct_ref_3::<allocator<usize>, usize>(
            *__split_buffer_size_layout::<Self, usize>::__get_allocator(
                this as *mut __split_buffer_size_layout<Self, usize>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<Self, usize>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, usize>,
            end,
        );
    }
}

impl __split_buffer<basic_string<i8>> {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_string_ptr___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const basic_string<i8>>,
        __n: usize,
    ) {
        rt::scoped!(
            SplitBufferConstructTransactionStringAllocator,
            tx = SplitBufferConstructTransactionStringAllocator::new(
                this,
                SplitBufferSizeLayoutStringAllocator::end(this as *mut SplitBufferSizeLayoutStringAllocator),
                __n
            )
        );
        while tx.__pos != tx.__end {
            AllocatorTraitsStringBasicString::construct_string_string::<*const basic_string<i8>>(
                *SplitBufferSizeLayoutStringAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutStringAllocator,
                ),
                tx.__pos,
                __first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*const basic_string<i8>>::inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_string_ptr___wrap_iter_2(
        this: *mut Self,
        mut __first: __wrap_iter<*mut basic_string<i8>>,
        __n: usize,
    ) {
        rt::scoped!(
            SplitBufferConstructTransactionStringAllocator,
            tx = SplitBufferConstructTransactionStringAllocator::new(
                this,
                SplitBufferSizeLayoutStringAllocator::end(this as *mut SplitBufferSizeLayoutStringAllocator),
                __n
            )
        );
        while tx.__pos != tx.__end {
            AllocatorTraitsStringBasicString::construct_string_basic_string_string(
                *SplitBufferSizeLayoutStringAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutStringAllocator,
                ),
                tx.__pos,
                __first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*mut basic_string<i8>>::inc_2(&raw mut __first);
        }
    }
}
