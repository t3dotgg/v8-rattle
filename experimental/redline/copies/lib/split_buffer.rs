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
use crate::experimental::redline::core_::builder::{BuilderSlot, KnownKey, MemberSlot, PrivateName, Variable};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{
    ArgSpec, BuiltinFunction, BuiltinGlobal, BuiltinType, DiscoveredApi, DiscoveredMember, DiscoveredSignatureEntry,
    EnumList, OptionsBag,
};
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::corpus::corpus::RarityStateEntry;
use crate::experimental::redline::engine::amplifier::Rule;
use crate::experimental::redline::engine::fuzzer::{TargetFlagEntry, Worker};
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
use crate::lib::iterator::{distance, move_iterator};
use crate::lib::memory::{ProgramPtr, allocator, allocator_traits, default_delete, unique_ptr};
use crate::lib::split_buffer::{
    SplitBufferAllocator, SplitBufferConstructTransaction, SplitBufferConstructTransactionArgSpec,
    SplitBufferConstructTransactionBindingSplitBufferPointerLayout,
    SplitBufferConstructTransactionBindingSplitBufferSizeLayout, SplitBufferConstructTransactionExpression,
    SplitBufferConstructTransactionNode, SplitBufferConstructTransactionScopeSplitBufferPointerLayout,
    SplitBufferConstructTransactionScopeSplitBufferSizeLayout, SplitBufferConstructTransactionStatement,
    SplitBufferConstructTransactionSwitchCase, SplitBufferConstructTransactionVariable,
    SplitBufferConstructTransactionVariableDeclarator, SplitBufferUsize, __split_buffer, __split_buffer_size_layout,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::thread::thread;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

impl rt::Destroy for SplitBufferConstructTransactionVariable {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionVariable) {
        SplitBufferConstructTransactionVariable::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionBindingSplitBufferPointerLayout {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionBindingSplitBufferPointerLayout) {
        SplitBufferConstructTransactionBindingSplitBufferPointerLayout::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionBindingSplitBufferSizeLayout {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionBindingSplitBufferSizeLayout) {
        SplitBufferConstructTransactionBindingSplitBufferSizeLayout::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionExpression) {
        SplitBufferConstructTransactionExpression::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionNode) {
        SplitBufferConstructTransactionNode::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionScopeSplitBufferPointerLayout {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionScopeSplitBufferPointerLayout) {
        SplitBufferConstructTransactionScopeSplitBufferPointerLayout::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionScopeSplitBufferSizeLayout {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionScopeSplitBufferSizeLayout) {
        SplitBufferConstructTransactionScopeSplitBufferSizeLayout::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionStatement) {
        SplitBufferConstructTransactionStatement::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSwitchCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSwitchCase) {
        SplitBufferConstructTransactionSwitchCase::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionVariableDeclarator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionVariableDeclarator) {
        SplitBufferConstructTransactionVariableDeclarator::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionArgSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionArgSpec) {
        SplitBufferConstructTransactionArgSpec::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransaction<usize, allocator<usize>, SplitBufferUsize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransaction<usize, allocator<usize>, SplitBufferUsize>) {
        SplitBufferConstructTransaction::<usize, allocator<usize>, SplitBufferUsize>::destroy(&*this)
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
impl rt::Destroy for __split_buffer<GenReturnOverrideAccessor> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<GenReturnOverrideAccessor>) {
        __split_buffer::<GenReturnOverrideAccessor>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<BooleanMethodCallCandidate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BooleanMethodCallCandidate>) {
        __split_buffer::<BooleanMethodCallCandidate>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<GenReturnOverrideReceiver> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<GenReturnOverrideReceiver>) {
        __split_buffer::<GenReturnOverrideReceiver>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<ViewInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<ViewInfo>>) { __split_buffer::<Ptr<ViewInfo>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<BuiltinGlobal>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<BuiltinGlobal>>) {
        __split_buffer::<Ptr<BuiltinGlobal>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<Component>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Component>>) { __split_buffer::<Ptr<Component>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<KnownKey>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<KnownKey>>) { __split_buffer::<Ptr<KnownKey>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<PrivateName>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<PrivateName>>) {
        __split_buffer::<Ptr<PrivateName>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<Program>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Program>>) { __split_buffer::<Ptr<Program>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<Variable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Variable>>) { __split_buffer::<Ptr<Variable>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<ExpressionSimplifierSlot> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ExpressionSimplifierSlot>) {
        __split_buffer::<ExpressionSimplifierSlot>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Hit> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Hit>) { __split_buffer::<Hit>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<HostObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<HostObject>) { __split_buffer::<HostObject>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Param> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Param>) { __split_buffer::<Param>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<RarityStateEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<RarityStateEntry>) {
        __split_buffer::<RarityStateEntry>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Rule> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Rule>) { __split_buffer::<Rule>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<ViewInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ViewInfo>) { __split_buffer::<ViewInfo>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<WasmBuilderGlobal> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmBuilderGlobal>) {
        __split_buffer::<WasmBuilderGlobal>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<MemberSlot> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MemberSlot>) { __split_buffer::<MemberSlot>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<BuilderSlot> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BuilderSlot>) { __split_buffer::<BuilderSlot>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<BuiltinFunction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BuiltinFunction>) { __split_buffer::<BuiltinFunction>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<BuiltinGlobal> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BuiltinGlobal>) {
        __split_buffer::<BuiltinGlobal>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<BuiltinType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BuiltinType>) { __split_buffer::<BuiltinType>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<CaptureTrigger> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CaptureTrigger>) { __split_buffer::<CaptureTrigger>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<ClassMemberPlanMember> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ClassMemberPlanMember>) {
        __split_buffer::<ClassMemberPlanMember>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<CoverageMapRegion> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CoverageMapRegion>) {
        __split_buffer::<CoverageMapRegion>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<WatchRun> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WatchRun>) { __split_buffer::<WatchRun>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<DiscoveredApi> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DiscoveredApi>) {
        __split_buffer::<DiscoveredApi>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<DiscoveredMember> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DiscoveredMember>) {
        __split_buffer::<DiscoveredMember>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<EnumList> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EnumList>) { __split_buffer::<EnumList>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<DiscoveredSignatureEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DiscoveredSignatureEntry>) {
        __split_buffer::<DiscoveredSignatureEntry>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<ExploreArg> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ExploreArg>) { __split_buffer::<ExploreArg>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<ExploreProbe> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ExploreProbe>) {
        __split_buffer::<ExploreProbe>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<TargetFlagEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TargetFlagEntry>) {
        __split_buffer::<TargetFlagEntry>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<GenContext> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<GenContext>) { __split_buffer::<GenContext>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<Generator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Generator>>) { __split_buffer::<Ptr<Generator>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<JsonValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<JsonValue>) { __split_buffer::<JsonValue>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<KnownKey> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<KnownKey>) { __split_buffer::<KnownKey>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<Mutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Mutator>>) { __split_buffer::<Ptr<Mutator>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<OptionsBag> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<OptionsBag>) { __split_buffer::<OptionsBag>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<PrivateName> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PrivateName>) { __split_buffer::<PrivateName>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<Reducer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Reducer>>) { __split_buffer::<Ptr<Reducer>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<Tunable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Tunable>>) { __split_buffer::<Ptr<Tunable>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Variable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Variable>) { __split_buffer::<Variable>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<WasmSignature> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmSignature>) {
        __split_buffer::<WasmSignature>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<ArenaDestructor> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ArenaDestructor>) { __split_buffer::<ArenaDestructor>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<ArenaSegment> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ArenaSegment>) { __split_buffer::<ArenaSegment>::destroy(&*this) }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<Binding>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<Binding>>) {
        SplitBufferAllocator::<Ptr<Binding>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<Binding>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Binding>>) { __split_buffer::<Ptr<Binding>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<Expression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Expression>>) { __split_buffer::<Ptr<Expression>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<Identifier>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Identifier>>) { __split_buffer::<Ptr<Identifier>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<Node>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Node>>) { __split_buffer::<Ptr<Node>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<NodeSpan> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<NodeSpan>) { __split_buffer::<NodeSpan>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<ParserFunctionState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ParserFunctionState>) {
        __split_buffer::<ParserFunctionState>::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<Scope>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<Scope>>) {
        SplitBufferAllocator::<Ptr<Scope>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<Scope>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Scope>>) { __split_buffer::<Ptr<Scope>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<AnnexBFunction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<AnnexBFunction>) { __split_buffer::<AnnexBFunction>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<PendingReference> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PendingReference>) {
        __split_buffer::<PendingReference>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<Statement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Statement>>) { __split_buffer::<Ptr<Statement>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<SwitchCase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<SwitchCase>>) { __split_buffer::<Ptr<SwitchCase>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<TemplateElement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<TemplateElement>>) {
        __split_buffer::<Ptr<TemplateElement>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<VariableDeclarator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<VariableDeclarator>>) {
        __split_buffer::<Ptr<VariableDeclarator>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<Ptr<BuiltinGlobal>, Ptr<BuiltinFunction>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<Ptr<BuiltinGlobal>, Ptr<BuiltinFunction>>>) {
        __split_buffer::<pair<Ptr<BuiltinGlobal>, Ptr<BuiltinFunction>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<BuilderSlot, Ptr<Statement>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<BuilderSlot, Ptr<Statement>>>) {
        __split_buffer::<pair<BuilderSlot, Ptr<Statement>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<string, JsonValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<string, JsonValue>>) {
        __split_buffer::<pair<string, JsonValue>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<string_view, bool>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<string_view, bool>>) {
        __split_buffer::<pair<string_view, bool>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<string_view, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<string_view, i32>>) {
        __split_buffer::<pair<string_view, i32>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<string_view, Ptr<Expression>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<string_view, Ptr<Expression>>>) {
        __split_buffer::<pair<string_view, Ptr<Expression>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<u32, f64>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<u32, f64>>) { __split_buffer::<pair<u32, f64>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<ProgramPtr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ProgramPtr>) { __split_buffer::<ProgramPtr>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<thread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<thread>) { __split_buffer::<thread>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<unique_ptr<Generator, default_delete<Generator>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Generator, default_delete<Generator>>>) {
        __split_buffer::<unique_ptr<Generator, default_delete<Generator>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Mutator, default_delete<Mutator>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Mutator, default_delete<Mutator>>>) {
        __split_buffer::<unique_ptr<Mutator, default_delete<Mutator>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Reducer, default_delete<Reducer>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Reducer, default_delete<Reducer>>>) {
        __split_buffer::<unique_ptr<Reducer, default_delete<Reducer>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Worker, default_delete<Worker>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Worker, default_delete<Worker>>>) {
        __split_buffer::<unique_ptr<Worker, default_delete<Worker>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<vector<ArgSpec, allocator<ArgSpec>>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<vector<ArgSpec, allocator<ArgSpec>>>>) {
        SplitBufferAllocator::<Ptr<vector<ArgSpec, allocator<ArgSpec>>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<vector<Ptr<Expression>, allocator<Ptr<Expression>>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>) {
        __split_buffer::<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>>) {
        __split_buffer::<Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<vector<Ptr<Statement>, allocator<Ptr<Statement>>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>) {
        __split_buffer::<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<vector<usize, allocator<usize>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<vector<usize, allocator<usize>>>) {
        __split_buffer::<vector<usize, allocator<usize>>>::destroy_2::<()>(&*this)
    }
}

impl SplitBufferUsize {
    #[inline]
    pub unsafe fn __construct_at_end(&self, __first: move_iterator<Ptr<usize>>, __last: move_iterator<Ptr<usize>>) {
        self.__construct_at_end_with_size(__first, distance(__first, __last) as usize);
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size(&self, __first: move_iterator<Ptr<usize>>, __n: usize) {
        rt::scoped!(SplitBufferConstructTransaction<usize, allocator<usize>, Self>, tx = SplitBufferConstructTransaction::<usize, allocator<usize>, Self>::new(self.p(), self.end(), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<usize>>::construct_with_arg::<_, usize, _, _, 0, 0, false>(
                *self.__get_allocator(),
                tx.__pos,
                *__first.deref::<usize>(),
            );
            tx.__pos = tx.__pos.add(1);
            __first.inc();
        }
    }

    #[inline]
    pub unsafe fn emplace_back(&self, __args: Ptr<usize>) {
        let mut end = self.end();
        if self.__back_spare() == 0 {
            if self.__front_spare() > 0 {
                let mut d = self.__front_spare() as isize;
                d = d.wrapping_add(1) / 2;
                end = move_(self.begin(), end, self.begin().offset(d.wrapping_neg()));
                self.__set_valid_range(self.begin().offset(d.wrapping_neg()), end);
            } else {
                let c: usize = 2usize.wrapping_mul(self.capacity()).max(1);
                rt::scoped!(Self, t = Self::new_2(c, c / 4, *self.__get_allocator()));
                t.__construct_at_end(move_iterator::new(self.begin()), move_iterator::new(end));
                __split_buffer_size_layout::<Self, usize>::__swap_without_allocator(self, t.base.p());
            }
        }
        allocator_traits::<allocator<usize>>::construct_with_arg::<_, Ptr<usize>, _, _, 0, 0, false>(
            *self.__get_allocator(),
            end,
            *__args,
        );
        end = end.add(1);
        self.__set_sentinel(end);
    }
}
