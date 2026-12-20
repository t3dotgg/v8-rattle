// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/allocator_traits.h, third_party/libc++/src/include/__memory/assume_aligned.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/destroy.h, third_party/libc++/src/include/__memory/shared_ptr.h, third_party/libc++/src/include/__memory/uninitialized_algorithms.h, third_party/libc++/src/include/__memory/unique_ptr.h

use crate::experimental::redline::commands::roundtrip_command::HarnessRunClosure;
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::corpus::corpus::{
    Corpus, ProductiveSeeds, ProductiveSeedsVtable, RarityPartners, RarityPartnersVtable, RaritySeeds,
    RaritySeedsVtable, RarityState, RarityStateParams, RecencySeeds, RecencySeedsVtable, TournamentSeeds,
    TournamentSeedsVtable, UniformPartners, UniformPartnersVtable, UniformSeeds, UniformSeedsVtable,
};
use crate::experimental::redline::engine::amplifier::{
    AmplifyStrategy, AmplifyStrategyVtable, FlagsStrategy, FlagsStrategyVtable, NoneStrategy, NoneStrategyVtable,
};
use crate::experimental::redline::engine::fuzzer::{Fuzzer, Worker};
use crate::experimental::redline::fast::ast::{Node, Statement};
use crate::experimental::redline::generators::codegen::CodeGen;
use crate::experimental::redline::generators::generator::{GenContext, Generator, GeneratorVtable};
use crate::experimental::redline::generators::generators::{FnGenerator, FnGeneratorVtable};
use crate::experimental::redline::minimizer::minimizer::{
    DataflowReducer, DataflowReducerVtable, ExpressionSimplifier, ExpressionSimplifierVtable, ListTrimmer,
    ListTrimmerVtable, Reducer, ReducerVtable, StatementRemover, StatementRemoverVtable, Truncator, TruncatorVtable,
    Unwrapper, UnwrapperVtable,
};
use crate::experimental::redline::mutators::explore::{ExploreMutator, ExploreMutatorVtable};
use crate::experimental::redline::mutators::mutator::{Mutator, MutatorVtable};
use crate::experimental::redline::mutators::mutators::{
    CallMutator, CallMutatorVtable, CombineMutator, CombineMutatorVtable, DuplicateMutator, DuplicateMutatorVtable,
    ExpressionMutator, ExpressionMutatorVtable, InputMutator, InputMutatorVtable, InsertMutator, InsertMutatorVtable,
    OperationMutator, OperationMutatorVtable, RemoveMutator, RemoveMutatorVtable, ReorderMutator, ReorderMutatorVtable,
    SpliceMutator, SpliceMutatorVtable, WrapMutator, WrapMutatorVtable,
};
use crate::experimental::redline::mutators::probing::{ProbingMutator, ProbingMutatorVtable};
use crate::imports::__get_deleter;
use crate::lib::deque;
use crate::lib::algorithm::{
    UnwrapIterImplStringPtrWrapIter_2, __rewrap_iter, __unwrap_iter, __unwrap_iter_impl, __unwrap_range_2,
};
use crate::lib::deque::DequeIteratorString_2;
use crate::lib::hash_table::__hash_node;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    AllocationGuardRarityState, AllocatorDestroyRangeReverseNodePtr, AllocatorDestroyRangeReverseStringBasicString,
    AllocatorDestroyRangeReverseThread, AllocatorDestroyRangeReverseTunable,
    AllocatorStringHashValueTypeHashNodeAction, AllocatorStringValueTypeTreeNodeHit,
    AllocatorStringValueTypeTreeNodeStringMapUsize, AllocatorTraitsStringBasicString, SharedPtrEmplaceVtable,
    SharedPtrEmplaceVtable_2, SharedPtrPointerProgram, SharedPtrPointerVtableProgram, UniquePtrAmplifyStrategy,
    UniquePtrArgSpec, UniquePtrBinding, UniquePtrBuilderSlotBuilderSlot, UniquePtrBuilderSlotDestructN,
    UniquePtrCallMutator, UniquePtrCombineMutator, UniquePtrCorpus, UniquePtrCoverageMap, UniquePtrDataChannel,
    UniquePtrDataflowReducer, UniquePtrDuplicateMutator, UniquePtrEnvironment, UniquePtrExploreMutator,
    UniquePtrExpressionMutator, UniquePtrExpressionSimplifier, UniquePtrFeatureWeights, UniquePtrFlagsStrategy,
    UniquePtrFnGenerator, UniquePtrGenerator, UniquePtrGeneratorAdaptiveSelector, UniquePtrGeneratorSelector,
    UniquePtrGeneratorSet, UniquePtrGeneratorWeightedSelector, UniquePtrIdentifierPtrHashNode, UniquePtrInputMutator,
    UniquePtrInsertMutator, UniquePtrListTrimmer, UniquePtrMinimizer, UniquePtrMutator,
    UniquePtrMutatorAdaptiveSelector, UniquePtrMutatorSelector, UniquePtrMutatorSet, UniquePtrMutatorWeightedSelector,
    UniquePtrNoneStrategy, UniquePtrOperationMutator, UniquePtrProbingMutator, UniquePtrProductiveSeeds,
    UniquePtrProgram, UniquePtrProgramSelector, UniquePtrRarityPartners, UniquePtrRaritySeeds, UniquePtrRecencySeeds,
    UniquePtrReducer, UniquePtrRemoveMutator, UniquePtrReorderMutator, UniquePtrReprlChild, UniquePtrScopeAnalysis,
    UniquePtrScopePtr, UniquePtrScriptRunner, UniquePtrSpliceMutator, UniquePtrStatementPtrHashNode,
    UniquePtrStatementPtrVectorPtrHashNode, UniquePtrStatementRemover, UniquePtrStringHashValueTypeHashNodeAction,
    UniquePtrStringValueTypeTreeNodeHit, UniquePtrStringValueTypeTreeNodeSelectorRegistryEntry,
    UniquePtrStringValueTypeTreeNodeSelectorRegistryEntry_2, UniquePtrStringValueTypeTreeNodeSelectorRegistryEntry_3,
    UniquePtrStringValueTypeTreeNodeStringMapUsize, UniquePtrStringViewHashValueTypeHashNode,
    UniquePtrStringViewValueTypeTreeNode, UniquePtrSyntaxChecker, UniquePtrThreadStructUniquePtrTupleLaunchClosure,
    UniquePtrThreadStructUniquePtrTupleRunClosure, UniquePtrTournamentSeeds, UniquePtrTree, UniquePtrTruncator,
    UniquePtrU32HashValueTypeHashNodeI32, UniquePtrU32HashValueTypeHashNodeUsizeVector,
    UniquePtrU32U32TemporaryBufferDeleter, UniquePtrUniformPartners, UniquePtrUniformSeeds, UniquePtrUnwrapper,
    UniquePtrUsizeAtomicArray, UniquePtrUsizeValueTypeTreeNodeSignatureInfo,
    UniquePtrUsizeValueTypeTreeNodeUsizeVector, UniquePtrWorker, UniquePtrWrapMutator, __construct_at_vector_ref,
    __destruct_n, __shared_weak_count, allocator, allocator_traits, default_delete, shared_ptr,
    shared_ptr_shared_ptr_default_delete, unique_ptr_2,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::thread::thread;
use crate::lib::tree::{TreeNodeI8CharTraitsString, __tree_node, __tree_node_destructor};
use crate::lib::tuple::{tuple, tuple_5};
use crate::lib::typeinfo::type_info;
use crate::lib::utility::{
    PairStringBasicStringConstAction, PairStringBasicStringConstHit, PairStringBasicStringConstStringBasicStringConst,
    PairStringBasicStringConstStringMapUsize, __exception_guard_noexceptions, __make_exception_guard,
    piecewise_construct_t,
};
use crate::lib::vector::{VectorStatementPtrAllocator, VectorStringAllocator};
use crate::opaque::{HashValueTypeAction, ValueTypeHit, ValueTypeStringMapUsize};

/// Helper class to allocate memory using an Allocator in an exception safe
/// manner.
///
/// The intended usage of this class is as follows:
///
/// 0
/// 1     __allocation_guard<SomeAllocator> guard(alloc, 10);
/// 2     do_some_initialization_that_may_throw(guard.__get());
/// 3     save_allocated_pointer_in_a_noexcept_operation(guard.__release_ptr());
/// 4
///
/// If line (2) throws an exception during initialization of the memory, the
/// guard's destructor will be called, and the memory will be released using
/// Allocator deallocation. Otherwise, we release the memory from the guard on
/// line (3) in an operation that can't throw -- after that, the guard is not
/// responsible for the memory anymore.
///
/// This is similar to a unique_ptr, except it's easier to use with a
/// custom allocator.
impl rt::Destroy for AllocationGuardRarityState {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardRarityState) { AllocationGuardRarityState::destroy(this) }
}

impl allocator_traits<allocator<RarityState>> {
    #[inline]
    pub unsafe fn construct_rarity_state(
        p1: allocator<RarityState>,
        __p: *mut RarityState,
        __args: *const RarityStateParams,
    ) {
        __construct_at_rarity_state_params(__p, __args);
    }
}

impl allocator_traits<allocator<PairStringBasicStringConstStringBasicStringConst>> {
    #[inline]
    pub unsafe fn construct_string(
        p1: allocator<PairStringBasicStringConstStringBasicStringConst>,
        __p: *mut PairStringBasicStringConstStringBasicStringConst,
        __args: *const [i8; 7],
        __args_4: *const basic_string<i8>,
    ) {
        __construct_at_i8_string(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_string_ref_i8(
        p1: allocator<PairStringBasicStringConstStringBasicStringConst>,
        __p: *mut PairStringBasicStringConstStringBasicStringConst,
        __args: *const [i8; 9],
        __args_4: *mut basic_string<i8>,
    ) {
        __construct_at_i8_string_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_str_ref(
        p1: allocator<PairStringBasicStringConstStringBasicStringConst>,
        __p: *mut PairStringBasicStringConstStringBasicStringConst,
        __args: *const i8,
        __args_4: *mut *const i8,
    ) {
        __construct_at_str(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_string_ref_string(
        p1: allocator<PairStringBasicStringConstStringBasicStringConst>,
        __p: *mut PairStringBasicStringConstStringBasicStringConst,
        __args: *const basic_string<i8>,
        __args_4: *mut basic_string<i8>,
    ) {
        __construct_at_string(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<thread>> {
    #[inline]
    pub unsafe fn construct_thread(p1: allocator<thread>, __p: *mut thread, __args: *mut HarnessRunClosure) {
        __construct_at_run_closure(__p, __args);
    }
}

impl allocator_traits<allocator<VectorStatementPtrAllocator>> {
    #[inline]
    pub unsafe fn construct_statement(
        p1: allocator<VectorStatementPtrAllocator>,
        __p: *mut VectorStatementPtrAllocator,
        __args: *mut VectorStatementPtrAllocator,
    ) {
        __construct_at_vector_ref::<*mut Statement>(__p, __args);
    }
}

impl allocator_traits<AllocatorStringValueTypeTreeNodeStringMapUsize> {
    #[inline]
    pub unsafe fn destroy_string_pair_string(
        p1: AllocatorStringValueTypeTreeNodeStringMapUsize,
        __p: *mut PairStringBasicStringConstStringMapUsize,
    ) {
        __destroy_at(__p);
    }
}

impl allocator_traits<AllocatorStringValueTypeTreeNodeHit> {
    #[inline]
    pub unsafe fn destroy_string_pair_hit(
        p1: AllocatorStringValueTypeTreeNodeHit,
        __p: *mut PairStringBasicStringConstHit,
    ) {
        __destroy_at_2(__p);
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at_rarity_state_params(
    __location: *mut RarityState,
    params: *const RarityStateParams,
) -> *mut RarityState {
    RarityState::construct(__location, params);
    __location
}

#[inline]
pub unsafe fn construct_at_usize(
    __location: *mut __hash_node<HashValueTypeAction, PairStringBasicStringConstAction>,
    __hash: usize,
    __na: AllocatorStringHashValueTypeHashNodeAction,
    __args: piecewise_construct_t,
    __args_2: tuple<*const basic_string<i8>>,
    __args_3: tuple_5,
) -> *mut __hash_node<HashValueTypeAction, PairStringBasicStringConstAction> {
    __hash_node::<HashValueTypeAction, PairStringBasicStringConstAction>::construct_action(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_string___tree_node_allocator_ref(
    __location: *mut TreeNodeI8CharTraitsString,
    __na: allocator<TreeNodeI8CharTraitsString>,
    __args: basic_string_view<i8, CharTraitsI8>,
) -> *mut TreeNodeI8CharTraitsString {
    TreeNodeI8CharTraitsString::construct_string_basic_string(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_string(
    __location: *mut PairStringBasicStringConstStringBasicStringConst,
    __u1: *const basic_string<i8>,
    __u2: *mut basic_string<i8>,
) -> *mut PairStringBasicStringConstStringBasicStringConst {
    PairStringBasicStringConstStringBasicStringConst::construct_with_u1_string_ref_string(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_i8_string(
    __location: *mut PairStringBasicStringConstStringBasicStringConst,
    __u1: *const [i8; 7],
    __u2: *const basic_string<i8>,
) -> *mut PairStringBasicStringConstStringBasicStringConst {
    PairStringBasicStringConstStringBasicStringConst::construct_with_u1_string_i8(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_i8_string_ref(
    __location: *mut PairStringBasicStringConstStringBasicStringConst,
    __u1: *const [i8; 9],
    __u2: *mut basic_string<i8>,
) -> *mut PairStringBasicStringConstStringBasicStringConst {
    PairStringBasicStringConstStringBasicStringConst::construct_with_u1_string_ref_i8(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_str(
    __location: *mut PairStringBasicStringConstStringBasicStringConst,
    __u1: *const i8,
    __u2: *mut *const i8,
) -> *mut PairStringBasicStringConstStringBasicStringConst {
    PairStringBasicStringConstStringBasicStringConst::construct_with_u1_str_ref_str(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_run_closure(__location: *mut thread, __f: *mut HarnessRunClosure) -> *mut thread {
    thread::construct_from_run_closure(__location, __f);
    __location
}

#[inline]
pub unsafe fn __construct_at_rarity_state_params(
    __location: *mut RarityState,
    __args: *const RarityStateParams,
) -> *mut RarityState {
    construct_at_rarity_state_params(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_usize(
    __location: *mut __hash_node<HashValueTypeAction, PairStringBasicStringConstAction>,
    __args: usize,
    __args_3: AllocatorStringHashValueTypeHashNodeAction,
    __args_4: piecewise_construct_t,
    __args_5: tuple<*const basic_string<i8>>,
    __args_6: tuple_5,
) -> *mut __hash_node<HashValueTypeAction, PairStringBasicStringConstAction> {
    construct_at_usize(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_string___tree_node_allocator_ref(
    __location: *mut TreeNodeI8CharTraitsString,
    __args: allocator<TreeNodeI8CharTraitsString>,
    __args_3: basic_string_view<i8, CharTraitsI8>,
) -> *mut TreeNodeI8CharTraitsString {
    construct_at_string___tree_node_allocator_ref(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_i8_string(
    __location: *mut PairStringBasicStringConstStringBasicStringConst,
    __args: *const [i8; 7],
    __args_3: *const basic_string<i8>,
) -> *mut PairStringBasicStringConstStringBasicStringConst {
    construct_at_i8_string(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_i8_string_ref(
    __location: *mut PairStringBasicStringConstStringBasicStringConst,
    __args: *const [i8; 9],
    __args_3: *mut basic_string<i8>,
) -> *mut PairStringBasicStringConstStringBasicStringConst {
    construct_at_i8_string_ref(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_str(
    __location: *mut PairStringBasicStringConstStringBasicStringConst,
    __args: *const i8,
    __args_3: *mut *const i8,
) -> *mut PairStringBasicStringConstStringBasicStringConst {
    construct_at_str(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_string(
    __location: *mut PairStringBasicStringConstStringBasicStringConst,
    __args: *const basic_string<i8>,
    __args_3: *mut basic_string<i8>,
) -> *mut PairStringBasicStringConstStringBasicStringConst {
    construct_at_string(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_run_closure(__location: *mut thread, __args: *mut HarnessRunClosure) -> *mut thread {
    construct_at_run_closure(__location, __args)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at(__loc: *mut PairStringBasicStringConstStringMapUsize) {
    PairStringBasicStringConstStringMapUsize::destroy_string_map(__loc);
}

#[inline]
pub unsafe fn __destroy_at_2(__loc: *mut PairStringBasicStringConstHit) {
    PairStringBasicStringConstHit::destroy_hit(__loc);
}

/// Destroy all elements in [__first, __last) from left to right using allocator destruction.
#[inline]
pub unsafe fn __allocator_destroy(__alloc: *mut allocator<thread>, mut __first: *mut thread, __last: *mut thread) {
    while __first != __last {
        allocator_traits::<allocator<thread>>::destroy_thread(*__alloc, __first);
        __first = __first.add(1);
    }
}

impl SharedPtrPointerProgram {
    #[inline]
    pub unsafe fn new(
        __p: *mut Program,
        __d: shared_ptr_shared_ptr_default_delete<Program, Program>,
        __a: allocator<Program>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_PROGRAM_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

unsafe extern "C" fn shared_ptr_pointer_program_vtable_destroy(p0: *mut SharedPtrPointerProgram) {
    SharedPtrPointerProgram::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_program_vtable_delete(p0: *mut SharedPtrPointerProgram) {
    SharedPtrPointerProgram::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_program_vtable___on_zero_shared(p0: *mut SharedPtrPointerProgram) {
    SharedPtrPointerProgram::__on_zero_shared::<()>(p0)
}
unsafe extern "C" fn shared_ptr_pointer_program_vtable___get_deleter(
    p0: *const SharedPtrPointerProgram,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_program_vtable___on_zero_shared_weak(p0: *mut SharedPtrPointerProgram) {
    SharedPtrPointerProgram::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_PROGRAM_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableProgram>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtableProgram {
            destroy: shared_ptr_pointer_program_vtable_destroy,
            delete: shared_ptr_pointer_program_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_program_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_program_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_program_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

impl SharedPtrEmplaceVtable<RarityState> {
    #[inline]
    pub unsafe fn construct_rarity_state(
        this: *mut Self,
        __a: allocator<RarityState>,
        __args: *const RarityStateParams,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<RarityState>>::construct_rarity_state(
            allocator::<RarityState> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

unsafe extern "C" fn shared_ptr_emplace_vtable_destroy(p0: *mut SharedPtrEmplaceVtable<RarityState>) {
    SharedPtrEmplaceVtable::<RarityState>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_vtable_delete(p0: *mut SharedPtrEmplaceVtable<RarityState>) {
    SharedPtrEmplaceVtable::<RarityState>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_vtable___on_zero_shared(p0: *mut SharedPtrEmplaceVtable<RarityState>) {
    SharedPtrEmplaceVtable::<RarityState>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<RarityState>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_vtable___on_zero_shared_weak(p0: *mut SharedPtrEmplaceVtable<RarityState>) {
    SharedPtrEmplaceVtable::<RarityState>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable_2<RarityState>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable_2::<RarityState> {
            destroy: shared_ptr_emplace_vtable_destroy,
            delete: shared_ptr_emplace_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_vtable___on_zero_shared_weak,
        },
    },));

#[inline]
pub unsafe fn eq(__x: shared_ptr<Program, *const Program>, __y: shared_ptr<Program, *const Program>) -> bool {
    __x.get() == __y.get()
}

/// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
///
/// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
/// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_tunable(
    __alloc: *mut allocator<*const Tunable>,
    mut __first1: *const *mut Tunable,
    __last1: *const *mut Tunable,
    mut __first2: *mut *const Tunable,
) -> *mut *const Tunable {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseTunable>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverseTunable>,
        AllocatorDestroyRangeReverseTunable,
    >(&raw mut guard, AllocatorDestroyRangeReverseTunable::new(__alloc, &raw mut destruct_first, &raw mut __first2));
    while __first1 != __last1 {
        allocator_traits::<allocator<*const Tunable>>::construct_ptr_ptr_ptr(*__alloc, __first2, *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverseTunable>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_statement(
    __alloc: *mut allocator<*mut Node>,
    mut __first1: *mut *mut Statement,
    __last1: *mut *mut Statement,
    mut __first2: *mut *mut Node,
) -> *mut *mut Node {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseNodePtr>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverseNodePtr>,
        AllocatorDestroyRangeReverseNodePtr,
    >(&raw mut guard, AllocatorDestroyRangeReverseNodePtr::new(__alloc, &raw mut destruct_first, &raw mut __first2));
    while __first1 != __last1 {
        allocator_traits::<allocator<*mut Node>>::construct_ptr::<allocator<*mut Node>, Node, Statement>(
            *__alloc, __first2, *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverseNodePtr>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_string___deque_iterator(
    __alloc: *mut allocator<basic_string<i8>>,
    mut __first1: DequeIteratorString_2,
    __last1: DequeIteratorString_2,
    mut __first2: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseStringBasicString>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverseStringBasicString>,
        AllocatorDestroyRangeReverseStringBasicString,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverseStringBasicString::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while !deque::eq::<basic_string<i8>>(__first1, __last1) {
        AllocatorTraitsStringBasicString::construct_string_basic_string_string(*__alloc, __first2, __first1.deref());
        DequeIteratorString_2::inc::<21>(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverseStringBasicString>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_string_ptr(
    __alloc: *mut allocator<basic_string<i8>>,
    mut __first1: *mut basic_string<i8>,
    __last1: *mut basic_string<i8>,
    mut __first2: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseStringBasicString>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverseStringBasicString>,
        AllocatorDestroyRangeReverseStringBasicString,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverseStringBasicString::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        AllocatorTraitsStringBasicString::construct_string_basic_string_string(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverseStringBasicString>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_tunable(
    __alloc: *mut allocator<*const Tunable>,
    __first1: __wrap_iter<*const *mut Tunable>,
    __last1: __wrap_iter<*const *mut Tunable>,
    __first2: *mut *const Tunable,
) -> *mut *const Tunable {
    let unwrapped_range = __unwrap_range_2::<
        __wrap_iter<*const *mut Tunable>,
        *const *mut Tunable,
        __unwrap_iter_impl<__wrap_iter<*const *mut Tunable>>,
    >(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_tunable(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter::<*mut *const Tunable>(__first2),
    );
    __rewrap_iter::<*mut *const Tunable, *mut *const Tunable, __unwrap_iter_impl<*mut *const Tunable>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_string(
    __alloc: *mut allocator<basic_string<i8>>,
    __first1: __wrap_iter<*mut basic_string<i8>>,
    __last1: __wrap_iter<*mut basic_string<i8>>,
    __first2: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    let unwrapped_range = __unwrap_range_2::<
        __wrap_iter<*mut basic_string<i8>>,
        *mut basic_string<i8>,
        UnwrapIterImplStringPtrWrapIter_2,
    >(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_string_ptr(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter::<*mut basic_string<i8>>(__first2),
    );
    __rewrap_iter::<*mut basic_string<i8>, *mut basic_string<i8>, __unwrap_iter_impl<*mut basic_string<i8>>>(
        __first2, result,
    )
}

/// __uninitialized_allocator_relocate relocates the objects in [__first, __last) into __result.
/// Relocation means that the objects in [__first, __last) are placed into __result as-if by move-construct and destroy,
/// except that the move constructor and destructor may never be called if they are known to be equivalent to a memcpy.
///
/// Preconditions:  __result doesn't contain any objects and [__first, __last) contains objects
/// Postconditions: __result contains the objects from [__first, __last) and
///                 [__first, __last) doesn't contain any objects
///
/// The strong exception guarantee is provided if any of the following are true:
/// - is_nothrow_move_constructible<_ValueType>
/// - is_copy_constructible<_ValueType>
/// - __is_trivially_relocatable_v<_ValueType>
#[inline]
pub unsafe fn __uninitialized_allocator_relocate(
    __alloc: *mut allocator<thread>,
    __first: *mut thread,
    __last: *mut thread,
    mut __result: *mut thread,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseThread>);
        __make_exception_guard::<
            __exception_guard_noexceptions<AllocatorDestroyRangeReverseThread>,
            AllocatorDestroyRangeReverseThread,
        >(
            &raw mut guard, AllocatorDestroyRangeReverseThread::new(__alloc, &raw mut destruct_first, &raw mut __result)
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<thread>>::construct_allocator_ref_6::<thread, *mut thread, false>(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<AllocatorDestroyRangeReverseThread>::__complete(&raw mut guard);
        __allocator_destroy(__alloc, __first, __last);
    }
}

impl default_delete<CallMutator> {
    #[inline]
    pub unsafe fn call_call_mutator(self, __ptr: *mut CallMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CallMutatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CombineMutator> {
    #[inline]
    pub unsafe fn call_combine_mutator(self, __ptr: *mut CombineMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CombineMutatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DataflowReducer> {
    #[inline]
    pub unsafe fn call_dataflow_reducer(self, __ptr: *mut DataflowReducer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DataflowReducerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DuplicateMutator> {
    #[inline]
    pub unsafe fn call_duplicate_mutator(self, __ptr: *mut DuplicateMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DuplicateMutatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExpressionMutator> {
    #[inline]
    pub unsafe fn call_expression_mutator(self, __ptr: *mut ExpressionMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExpressionMutatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExpressionSimplifier> {
    #[inline]
    pub unsafe fn call_expression_simplifier(self, __ptr: *mut ExpressionSimplifier) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExpressionSimplifierVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<FlagsStrategy> {
    #[inline]
    pub unsafe fn call_flags_strategy(self, __ptr: *mut FlagsStrategy) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FlagsStrategyVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<FnGenerator> {
    #[inline]
    pub unsafe fn call_fn_generator(self, __ptr: *mut FnGenerator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FnGeneratorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<InputMutator> {
    #[inline]
    pub unsafe fn call_input_mutator(self, __ptr: *mut InputMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InputMutatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<InsertMutator> {
    #[inline]
    pub unsafe fn call_insert_mutator(self, __ptr: *mut InsertMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InsertMutatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ListTrimmer> {
    #[inline]
    pub unsafe fn call_list_trimmer(self, __ptr: *mut ListTrimmer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ListTrimmerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<NoneStrategy> {
    #[inline]
    pub unsafe fn call_none_strategy(self, __ptr: *mut NoneStrategy) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NoneStrategyVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<OperationMutator> {
    #[inline]
    pub unsafe fn call_operation_mutator(self, __ptr: *mut OperationMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OperationMutatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ProductiveSeeds> {
    #[inline]
    pub unsafe fn call_productive_seeds(self, __ptr: *mut ProductiveSeeds) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ProductiveSeedsVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<RarityPartners> {
    #[inline]
    pub unsafe fn call_rarity_partners(self, __ptr: *mut RarityPartners) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RarityPartnersVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<RaritySeeds> {
    #[inline]
    pub unsafe fn call_rarity_seeds(self, __ptr: *mut RaritySeeds) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RaritySeedsVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<RecencySeeds> {
    #[inline]
    pub unsafe fn call_recency_seeds(self, __ptr: *mut RecencySeeds) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RecencySeedsVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<RemoveMutator> {
    #[inline]
    pub unsafe fn call_remove_mutator(self, __ptr: *mut RemoveMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RemoveMutatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ReorderMutator> {
    #[inline]
    pub unsafe fn call_reorder_mutator(self, __ptr: *mut ReorderMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ReorderMutatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SpliceMutator> {
    #[inline]
    pub unsafe fn call_splice_mutator(self, __ptr: *mut SpliceMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SpliceMutatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StatementRemover> {
    #[inline]
    pub unsafe fn call_statement_remover(self, __ptr: *mut StatementRemover) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StatementRemoverVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TournamentSeeds> {
    #[inline]
    pub unsafe fn call_tournament_seeds(self, __ptr: *mut TournamentSeeds) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TournamentSeedsVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Truncator> {
    #[inline]
    pub unsafe fn call_truncator(self, __ptr: *mut Truncator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TruncatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<UniformPartners> {
    #[inline]
    pub unsafe fn call_uniform_partners(self, __ptr: *mut UniformPartners) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UniformPartnersVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<UniformSeeds> {
    #[inline]
    pub unsafe fn call_uniform_seeds(self, __ptr: *mut UniformSeeds) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UniformSeedsVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Unwrapper> {
    #[inline]
    pub unsafe fn call_unwrapper(self, __ptr: *mut Unwrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UnwrapperVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<WrapMutator> {
    #[inline]
    pub unsafe fn call_wrap_mutator(self, __ptr: *mut WrapMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const WrapMutatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AmplifyStrategy> {
    #[inline]
    pub unsafe fn call_amplify_strategy(self, __ptr: *mut AmplifyStrategy) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AmplifyStrategyVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExploreMutator> {
    #[inline]
    pub unsafe fn call_explore_mutator(self, __ptr: *mut ExploreMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExploreMutatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Generator> {
    #[inline]
    pub unsafe fn call_generator(self, __ptr: *mut Generator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GeneratorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Mutator> {
    #[inline]
    pub unsafe fn call_mutator(self, __ptr: *mut Mutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MutatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ProbingMutator> {
    #[inline]
    pub unsafe fn call_probing_mutator(self, __ptr: *mut ProbingMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ProbingMutatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Reducer> {
    #[inline]
    pub unsafe fn call_reducer(self, __ptr: *mut Reducer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ReducerVtable)).delete)(__ptr);
        }
    }
}

impl UniquePtrStringValueTypeTreeNodeStringMapUsize {
    #[inline]
    pub unsafe fn destroy_string_map(this: *mut Self) {
        Self::reset_string___value_type___tree_node(
            this,
            std::ptr::null_mut::<__tree_node<ValueTypeStringMapUsize, PairStringBasicStringConstStringMapUsize>>(),
        );
    }

    #[inline]
    pub unsafe fn reset_string___value_type___tree_node(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeStringMapUsize, PairStringBasicStringConstStringMapUsize>,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<AllocatorStringValueTypeTreeNodeStringMapUsize>::call_string___value_type___tree_node_allocator(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl UniquePtrStringValueTypeTreeNodeHit {
    #[inline]
    pub unsafe fn destroy_hit(this: *mut Self) {
        Self::reset_string___value_type___tree_node(
            this,
            std::ptr::null_mut::<__tree_node<ValueTypeHit, PairStringBasicStringConstHit>>(),
        );
    }

    #[inline]
    pub unsafe fn reset_string___value_type___tree_node(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeHit, PairStringBasicStringConstHit>,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<AllocatorStringValueTypeTreeNodeHit>::call_string___value_type___tree_node_allocator(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl UniquePtrCallMutator {
    #[inline]
    pub unsafe fn reset_call_mutator(this: *mut Self, __p: *mut CallMutator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CallMutator> { _empty: 0, _of: std::marker::PhantomData }.call_call_mutator(tmp);
        }
    }
}

impl UniquePtrCombineMutator {
    #[inline]
    pub unsafe fn reset_combine_mutator(this: *mut Self, __p: *mut CombineMutator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CombineMutator> { _empty: 0, _of: std::marker::PhantomData }.call_combine_mutator(tmp);
        }
    }
}

impl UniquePtrDataflowReducer {
    #[inline]
    pub unsafe fn reset_dataflow_reducer(this: *mut Self, __p: *mut DataflowReducer) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DataflowReducer> { _empty: 0, _of: std::marker::PhantomData }.call_dataflow_reducer(tmp);
        }
    }
}

impl UniquePtrDuplicateMutator {
    #[inline]
    pub unsafe fn reset_duplicate_mutator(this: *mut Self, __p: *mut DuplicateMutator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DuplicateMutator> { _empty: 0, _of: std::marker::PhantomData }.call_duplicate_mutator(tmp);
        }
    }
}

impl UniquePtrExpressionMutator {
    #[inline]
    pub unsafe fn reset_expression_mutator(this: *mut Self, __p: *mut ExpressionMutator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ExpressionMutator> { _empty: 0, _of: std::marker::PhantomData }
                .call_expression_mutator(tmp);
        }
    }
}

impl UniquePtrExpressionSimplifier {
    #[inline]
    pub unsafe fn reset_expression_simplifier(this: *mut Self, __p: *mut ExpressionSimplifier) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ExpressionSimplifier> { _empty: 0, _of: std::marker::PhantomData }
                .call_expression_simplifier(tmp);
        }
    }
}

impl UniquePtrFlagsStrategy {
    #[inline]
    pub unsafe fn reset_flags_strategy(this: *mut Self, __p: *mut FlagsStrategy) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<FlagsStrategy> { _empty: 0, _of: std::marker::PhantomData }.call_flags_strategy(tmp);
        }
    }
}

impl UniquePtrFnGenerator {
    #[inline]
    pub unsafe fn reset_fn_generator(this: *mut Self, __p: *mut FnGenerator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<FnGenerator> { _empty: 0, _of: std::marker::PhantomData }.call_fn_generator(tmp);
        }
    }
}

impl UniquePtrInputMutator {
    #[inline]
    pub unsafe fn reset_input_mutator(this: *mut Self, __p: *mut InputMutator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<InputMutator> { _empty: 0, _of: std::marker::PhantomData }.call_input_mutator(tmp);
        }
    }
}

impl UniquePtrInsertMutator {
    #[inline]
    pub unsafe fn reset_insert_mutator(this: *mut Self, __p: *mut InsertMutator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<InsertMutator> { _empty: 0, _of: std::marker::PhantomData }.call_insert_mutator(tmp);
        }
    }
}

impl UniquePtrListTrimmer {
    #[inline]
    pub unsafe fn reset_list_trimmer(this: *mut Self, __p: *mut ListTrimmer) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ListTrimmer> { _empty: 0, _of: std::marker::PhantomData }.call_list_trimmer(tmp);
        }
    }
}

impl UniquePtrNoneStrategy {
    #[inline]
    pub unsafe fn reset_none_strategy(this: *mut Self, __p: *mut NoneStrategy) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<NoneStrategy> { _empty: 0, _of: std::marker::PhantomData }.call_none_strategy(tmp);
        }
    }
}

impl UniquePtrOperationMutator {
    #[inline]
    pub unsafe fn reset_operation_mutator(this: *mut Self, __p: *mut OperationMutator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<OperationMutator> { _empty: 0, _of: std::marker::PhantomData }.call_operation_mutator(tmp);
        }
    }
}

impl UniquePtrProductiveSeeds {
    #[inline]
    pub unsafe fn reset_productive_seeds(this: *mut Self, __p: *mut ProductiveSeeds) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ProductiveSeeds> { _empty: 0, _of: std::marker::PhantomData }.call_productive_seeds(tmp);
        }
    }
}

impl UniquePtrRarityPartners {
    #[inline]
    pub unsafe fn reset_rarity_partners(this: *mut Self, __p: *mut RarityPartners) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<RarityPartners> { _empty: 0, _of: std::marker::PhantomData }.call_rarity_partners(tmp);
        }
    }
}

impl UniquePtrRaritySeeds {
    #[inline]
    pub unsafe fn reset_rarity_seeds(this: *mut Self, __p: *mut RaritySeeds) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<RaritySeeds> { _empty: 0, _of: std::marker::PhantomData }.call_rarity_seeds(tmp);
        }
    }
}

impl UniquePtrRecencySeeds {
    #[inline]
    pub unsafe fn reset_recency_seeds(this: *mut Self, __p: *mut RecencySeeds) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<RecencySeeds> { _empty: 0, _of: std::marker::PhantomData }.call_recency_seeds(tmp);
        }
    }
}

impl UniquePtrRemoveMutator {
    #[inline]
    pub unsafe fn reset_remove_mutator(this: *mut Self, __p: *mut RemoveMutator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<RemoveMutator> { _empty: 0, _of: std::marker::PhantomData }.call_remove_mutator(tmp);
        }
    }
}

impl UniquePtrReorderMutator {
    #[inline]
    pub unsafe fn reset_reorder_mutator(this: *mut Self, __p: *mut ReorderMutator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ReorderMutator> { _empty: 0, _of: std::marker::PhantomData }.call_reorder_mutator(tmp);
        }
    }
}

impl UniquePtrSpliceMutator {
    #[inline]
    pub unsafe fn reset_splice_mutator(this: *mut Self, __p: *mut SpliceMutator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SpliceMutator> { _empty: 0, _of: std::marker::PhantomData }.call_splice_mutator(tmp);
        }
    }
}

impl UniquePtrStatementRemover {
    #[inline]
    pub unsafe fn reset_statement_remover(this: *mut Self, __p: *mut StatementRemover) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StatementRemover> { _empty: 0, _of: std::marker::PhantomData }.call_statement_remover(tmp);
        }
    }
}

impl UniquePtrTournamentSeeds {
    #[inline]
    pub unsafe fn reset_tournament_seeds(this: *mut Self, __p: *mut TournamentSeeds) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TournamentSeeds> { _empty: 0, _of: std::marker::PhantomData }.call_tournament_seeds(tmp);
        }
    }
}

impl UniquePtrTruncator {
    #[inline]
    pub unsafe fn reset_truncator(this: *mut Self, __p: *mut Truncator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Truncator> { _empty: 0, _of: std::marker::PhantomData }.call_truncator(tmp);
        }
    }
}

impl UniquePtrUniformPartners {
    #[inline]
    pub unsafe fn reset_uniform_partners(this: *mut Self, __p: *mut UniformPartners) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<UniformPartners> { _empty: 0, _of: std::marker::PhantomData }.call_uniform_partners(tmp);
        }
    }
}

impl UniquePtrUniformSeeds {
    #[inline]
    pub unsafe fn reset_uniform_seeds(this: *mut Self, __p: *mut UniformSeeds) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<UniformSeeds> { _empty: 0, _of: std::marker::PhantomData }.call_uniform_seeds(tmp);
        }
    }
}

impl UniquePtrUnwrapper {
    #[inline]
    pub unsafe fn reset_unwrapper(this: *mut Self, __p: *mut Unwrapper) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Unwrapper> { _empty: 0, _of: std::marker::PhantomData }.call_unwrapper(tmp);
        }
    }
}

impl UniquePtrWrapMutator {
    #[inline]
    pub unsafe fn reset_wrap_mutator(this: *mut Self, __p: *mut WrapMutator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<WrapMutator> { _empty: 0, _of: std::marker::PhantomData }.call_wrap_mutator(tmp);
        }
    }
}

impl UniquePtrAmplifyStrategy {
    #[inline]
    pub unsafe fn reset_amplify_strategy(this: *mut Self, __p: *mut AmplifyStrategy) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AmplifyStrategy> { _empty: 0, _of: std::marker::PhantomData }.call_amplify_strategy(tmp);
        }
    }
}

impl UniquePtrExploreMutator {
    #[inline]
    pub unsafe fn reset_explore_mutator(this: *mut Self, __p: *mut ExploreMutator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ExploreMutator> { _empty: 0, _of: std::marker::PhantomData }.call_explore_mutator(tmp);
        }
    }
}

impl UniquePtrGenerator {
    #[inline]
    pub unsafe fn reset_generator(this: *mut Self, __p: *mut Generator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Generator> { _empty: 0, _of: std::marker::PhantomData }.call_generator(tmp);
        }
    }
}

impl UniquePtrMutator {
    #[inline]
    pub unsafe fn reset_mutator(this: *mut Self, __p: *mut Mutator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Mutator> { _empty: 0, _of: std::marker::PhantomData }.call_mutator(tmp);
        }
    }
}

impl UniquePtrProbingMutator {
    #[inline]
    pub unsafe fn reset_probing_mutator(this: *mut Self, __p: *mut ProbingMutator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ProbingMutator> { _empty: 0, _of: std::marker::PhantomData }.call_probing_mutator(tmp);
        }
    }
}

impl UniquePtrReducer {
    #[inline]
    pub unsafe fn reset_reducer(this: *mut Self, __p: *mut Reducer) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Reducer> { _empty: 0, _of: std::marker::PhantomData }.call_reducer(tmp);
        }
    }
}

impl rt::Destroy for UniquePtrCallMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCallMutator) { UniquePtrCallMutator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrCombineMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCombineMutator) { UniquePtrCombineMutator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrDataflowReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDataflowReducer) { UniquePtrDataflowReducer::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrDuplicateMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDuplicateMutator) { UniquePtrDuplicateMutator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrExpressionMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExpressionMutator) { UniquePtrExpressionMutator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrExpressionSimplifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExpressionSimplifier) {
        UniquePtrExpressionSimplifier::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrFlagsStrategy {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFlagsStrategy) { UniquePtrFlagsStrategy::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrFnGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFnGenerator) { UniquePtrFnGenerator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrInputMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInputMutator) { UniquePtrInputMutator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrInsertMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInsertMutator) { UniquePtrInsertMutator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrListTrimmer {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrListTrimmer) { UniquePtrListTrimmer::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrNoneStrategy {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNoneStrategy) { UniquePtrNoneStrategy::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrOperationMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOperationMutator) { UniquePtrOperationMutator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrProductiveSeeds {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrProductiveSeeds) { UniquePtrProductiveSeeds::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrRarityPartners {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRarityPartners) { UniquePtrRarityPartners::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrRaritySeeds {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRaritySeeds) { UniquePtrRaritySeeds::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrRecencySeeds {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRecencySeeds) { UniquePtrRecencySeeds::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrRemoveMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRemoveMutator) { UniquePtrRemoveMutator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrReorderMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrReorderMutator) { UniquePtrReorderMutator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrSpliceMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSpliceMutator) { UniquePtrSpliceMutator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrStatementRemover {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStatementRemover) { UniquePtrStatementRemover::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTournamentSeeds {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTournamentSeeds) { UniquePtrTournamentSeeds::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTruncator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTruncator) { UniquePtrTruncator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrUniformPartners {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUniformPartners) { UniquePtrUniformPartners::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrUniformSeeds {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUniformSeeds) { UniquePtrUniformSeeds::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrUnwrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUnwrapper) { UniquePtrUnwrapper::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrWrapMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWrapMutator) { UniquePtrWrapMutator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrGeneratorAdaptiveSelector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrGeneratorAdaptiveSelector) {
        UniquePtrGeneratorAdaptiveSelector::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrMutatorAdaptiveSelector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMutatorAdaptiveSelector) {
        UniquePtrMutatorAdaptiveSelector::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrAmplifyStrategy {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAmplifyStrategy) { UniquePtrAmplifyStrategy::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrCorpus {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCorpus) { UniquePtrCorpus::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrCoverageMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCoverageMap) { UniquePtrCoverageMap::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrDataChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDataChannel) { UniquePtrDataChannel::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrEnvironment {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrEnvironment) { UniquePtrEnvironment::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrExploreMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExploreMutator) { UniquePtrExploreMutator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrFeatureWeights {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFeatureWeights) { UniquePtrFeatureWeights::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrGenerator) { UniquePtrGenerator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrGeneratorSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrGeneratorSet) { UniquePtrGeneratorSet::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrMinimizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMinimizer) { UniquePtrMinimizer::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMutator) { UniquePtrMutator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrMutatorSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMutatorSet) { UniquePtrMutatorSet::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrProbingMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrProbingMutator) { UniquePtrProbingMutator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrProgram {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrProgram) { UniquePtrProgram::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrReducer) { UniquePtrReducer::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrReprlChild {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrReprlChild) { UniquePtrReprlChild::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrScriptRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrScriptRunner) { UniquePtrScriptRunner::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrProgramSelector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrProgramSelector) {
        UniquePtrProgramSelector::destroy::<*const Program, (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrGeneratorSelector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrGeneratorSelector) {
        UniquePtrGeneratorSelector::destroy::<*mut Generator, (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrMutatorSelector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMutatorSelector) {
        UniquePtrMutatorSelector::destroy::<*mut Mutator, (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrSyntaxChecker {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSyntaxChecker) { UniquePtrSyntaxChecker::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrGeneratorWeightedSelector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrGeneratorWeightedSelector) {
        UniquePtrGeneratorWeightedSelector::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrMutatorWeightedSelector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMutatorWeightedSelector) {
        UniquePtrMutatorWeightedSelector::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWorker {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorker) { UniquePtrWorker::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrBinding {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBinding) { UniquePtrBinding::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrScopePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrScopePtr) { UniquePtrScopePtr::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrScopeAnalysis {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrScopeAnalysis) { UniquePtrScopeAnalysis::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTree) { UniquePtrTree::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrIdentifierPtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIdentifierPtrHashNode) { UniquePtrIdentifierPtrHashNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrStatementPtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStatementPtrHashNode) { UniquePtrStatementPtrHashNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrStringHashValueTypeHashNodeAction {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringHashValueTypeHashNodeAction) {
        UniquePtrStringHashValueTypeHashNodeAction::destroy_8(this)
    }
}

impl rt::Destroy for UniquePtrStringViewHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringViewHashValueTypeHashNode) {
        UniquePtrStringViewHashValueTypeHashNode::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrU32HashValueTypeHashNodeI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32HashValueTypeHashNodeI32) {
        UniquePtrU32HashValueTypeHashNodeI32::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrU32HashValueTypeHashNodeUsizeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32HashValueTypeHashNodeUsizeVector) {
        UniquePtrU32HashValueTypeHashNodeUsizeVector::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrStatementPtrVectorPtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStatementPtrVectorPtrHashNode) {
        UniquePtrStatementPtrVectorPtrHashNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeSelectorRegistryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeSelectorRegistryEntry) {
        UniquePtrStringValueTypeTreeNodeSelectorRegistryEntry::destroy_15(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeSelectorRegistryEntry_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeSelectorRegistryEntry_2) {
        UniquePtrStringValueTypeTreeNodeSelectorRegistryEntry_2::destroy_15(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeSelectorRegistryEntry_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeSelectorRegistryEntry_3) {
        UniquePtrStringValueTypeTreeNodeSelectorRegistryEntry_3::destroy_15(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeStringMapUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeStringMapUsize) {
        UniquePtrStringValueTypeTreeNodeStringMapUsize::destroy_string_map(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeHit {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeHit) {
        UniquePtrStringValueTypeTreeNodeHit::destroy_hit(this)
    }
}

impl rt::Destroy for UniquePtrStringViewValueTypeTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringViewValueTypeTreeNode) {
        UniquePtrStringViewValueTypeTreeNode::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrUsizeValueTypeTreeNodeSignatureInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeValueTypeTreeNodeSignatureInfo) {
        UniquePtrUsizeValueTypeTreeNodeSignatureInfo::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrUsizeValueTypeTreeNodeUsizeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeValueTypeTreeNodeUsizeVector) {
        UniquePtrUsizeValueTypeTreeNodeUsizeVector::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrBuilderSlotDestructN {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBuilderSlotDestructN) { UniquePtrBuilderSlotDestructN::destroy_2(this) }
}

impl rt::Destroy for UniquePtrBuilderSlotBuilderSlot {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBuilderSlotBuilderSlot) {
        UniquePtrBuilderSlotBuilderSlot::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrThreadStructUniquePtrTupleRunClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrThreadStructUniquePtrTupleRunClosure) {
        UniquePtrThreadStructUniquePtrTupleRunClosure::destroy_5(this)
    }
}

impl rt::Destroy for UniquePtrThreadStructUniquePtrTupleLaunchClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrThreadStructUniquePtrTupleLaunchClosure) {
        UniquePtrThreadStructUniquePtrTupleLaunchClosure::destroy_5(this)
    }
}

impl rt::Destroy for UniquePtrArgSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArgSpec) { UniquePtrArgSpec::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr_2<u32, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<u32, *mut __destruct_n>) {
        <unique_ptr_2<u32, *mut __destruct_n>>::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrU32U32TemporaryBufferDeleter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32U32TemporaryBufferDeleter) {
        UniquePtrU32U32TemporaryBufferDeleter::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrUsizeAtomicArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeAtomicArray) { UniquePtrUsizeAtomicArray::destroy(this) }
}

#[inline]
pub unsafe fn make_unique_u32(
    __args: *const i8,
    __args_2: *mut *const i8,
    __args_3: *mut f64,
    __args_4: *mut u32,
    __args_5: *mut Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut VectorStatementPtrAllocator) -> bool>,
) -> UniquePtrFnGenerator {
    rt::temp!(t, basic_string<i8>);
    let p = rt::operator_new(size_of::<FnGenerator>()) as *mut FnGenerator;
    <basic_string<i8>>::construct_with_s(t.p(), __args, rt::zeroed!(allocator<i8>));
    FnGenerator::construct(
        p,
        t.live(),
        basic_string_view::<i8, CharTraitsI8>::from_s(*__args_2),
        *__args_3,
        *__args_4,
        *__args_5,
    );
    UniquePtrFnGenerator::with_p(p)
}

#[inline]
pub unsafe fn make_unique_string(
    __args: *const [i8; 10],
    __args_2: *const [i8; 62],
    __args_3: *mut i32,
    __args_4: *mut VectorStringAllocator,
    __args_5: *mut bool,
) -> UniquePtrInsertMutator {
    rt::temp!(t, basic_string<i8>);
    rt::temp!(t_2, VectorStringAllocator);
    let p = rt::operator_new(size_of::<InsertMutator>()) as *mut InsertMutator;
    <basic_string<i8>>::construct_with_s(t.p(), __args as *const i8, rt::zeroed!(allocator<i8>));
    InsertMutator::construct(
        p,
        t.live(),
        basic_string_view::<i8, CharTraitsI8>::from_s(__args_2 as *const i8),
        *__args_3 as f64,
        {
            *t_2.p() = VectorStringAllocator::new_move(__args_4);
            t_2.live()
        },
        *__args_5,
        1,
        2,
        false,
        1,
        false,
    );
    UniquePtrInsertMutator::with_p(p)
}

#[inline]
pub unsafe fn make_unique_bool(
    __args: *const [i8; 7],
    __args_2: *const [i8; 65],
    __args_3: *mut i32,
    __args_4: *mut VectorStringAllocator,
    __args_5: *mut bool,
    __args_6: *mut i32,
    __args_7: *mut i32,
    __args_8: *mut bool,
    __args_9: *mut i32,
    __args_10: *mut bool,
) -> UniquePtrInsertMutator {
    rt::temp!(t, basic_string<i8>);
    rt::temp!(t_2, VectorStringAllocator);
    let p = rt::operator_new(size_of::<InsertMutator>()) as *mut InsertMutator;
    <basic_string<i8>>::construct_with_s(t.p(), __args as *const i8, rt::zeroed!(allocator<i8>));
    InsertMutator::construct(
        p,
        t.live(),
        basic_string_view::<i8, CharTraitsI8>::from_s(__args_2 as *const i8),
        *__args_3 as f64,
        {
            *t_2.p() = VectorStringAllocator::new_move(__args_4);
            t_2.live()
        },
        *__args_5,
        *__args_6,
        *__args_7,
        *__args_8,
        *__args_9,
        *__args_10,
    );
    UniquePtrInsertMutator::with_p(p)
}

#[inline]
pub unsafe fn make_unique_0(
    __args: *const [i8; 8],
    __args_2: *const [i8; 37],
    __args_3: *mut i32,
    __args_4: *mut VectorStringAllocator,
    __args_5: *mut bool,
    __args_6: *mut i32,
    __args_7: *mut i32,
    __args_8: *mut bool,
    __args_9: *mut i32,
) -> UniquePtrInsertMutator {
    rt::temp!(t, basic_string<i8>);
    rt::temp!(t_2, VectorStringAllocator);
    let p = rt::operator_new(size_of::<InsertMutator>()) as *mut InsertMutator;
    <basic_string<i8>>::construct_with_s(t.p(), __args as *const i8, rt::zeroed!(allocator<i8>));
    InsertMutator::construct(
        p,
        t.live(),
        basic_string_view::<i8, CharTraitsI8>::from_s(__args_2 as *const i8),
        *__args_3 as f64,
        {
            *t_2.p() = VectorStringAllocator::new_move(__args_4);
            t_2.live()
        },
        *__args_5,
        *__args_6,
        *__args_7,
        *__args_8,
        *__args_9,
        false,
    );
    UniquePtrInsertMutator::with_p(p)
}

#[inline]
pub unsafe fn make_unique(
    __args: *mut UniquePtrProgramSelector,
    __args_2: *mut UniquePtrProgramSelector,
) -> UniquePtrCorpus {
    let p = rt::operator_new(size_of::<Corpus>()) as *mut Corpus;
    Corpus::construct(p, UniquePtrProgramSelector::new_move(__args), UniquePtrProgramSelector::new_move(__args_2));
    UniquePtrCorpus::with_p(p)
}

#[inline]
pub unsafe fn make_unique_fuzzer(fuzzer: *mut Fuzzer, id: i32) -> UniquePtrWorker {
    let p = rt::operator_new(size_of::<Worker>()) as *mut Worker;
    Worker::construct(p, fuzzer, id);
    UniquePtrWorker::with_p(p)
}
