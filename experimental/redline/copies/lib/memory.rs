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

use crate::experimental::redline::base::v8_runtime::SyntaxChecker;
use crate::experimental::redline::commands::roundtrip_command::HarnessRunClosure;
use crate::experimental::redline::copies::lib::tuple::{TupleThreadStructLaunchClosure, TupleThreadStructRunClosure};
use crate::experimental::redline::core_::builder::BuilderSlot;
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::corpus::corpus::{
    Corpus, ProductiveSeeds, RarityPartners, RaritySeeds, RarityState, RarityStateParams, RecencySeeds,
    TournamentSeeds, UniformPartners, UniformSeeds,
};
use crate::experimental::redline::corpus::feature_weights::FeatureWeights;
use crate::experimental::redline::engine::amplifier::{AmplifyStrategy, FlagsStrategy, NoneStrategy};
use crate::experimental::redline::engine::fuzzer::{Fuzzer, Worker};
use crate::experimental::redline::exec::coverage::CoverageMap;
use crate::experimental::redline::exec::reprl::{DataChannel, ReprlChild};
use crate::experimental::redline::exec::runner::ScriptRunner;
use crate::experimental::redline::fast::ast::{Node, Statement};
use crate::experimental::redline::fast::scope::ScopeAnalysis;
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::CodeGen;
use crate::experimental::redline::generators::generator::{GenContext, Generator, GeneratorSet};
use crate::experimental::redline::generators::generators::FnGenerator;
use crate::experimental::redline::minimizer::minimizer::{
    DataflowReducer, ExpressionSimplifier, ListTrimmer, Minimizer, Reducer, StatementRemover, Truncator, Unwrapper,
};
use crate::experimental::redline::mutators::explore::ExploreMutator;
use crate::experimental::redline::mutators::mutator::{Mutator, MutatorSet};
use crate::experimental::redline::mutators::mutators::{
    CallMutator, CombineMutator, DuplicateMutator, ExpressionMutator, InputMutator, InsertMutator, OperationMutator,
    RemoveMutator, ReorderMutator, SpliceMutator, WrapMutator,
};
use crate::experimental::redline::mutators::probing::ProbingMutator;
use crate::imports::__get_deleter;
use crate::lib::deque;
use crate::lib::algorithm::{__rewrap_iter, __unwrap_iter, __unwrap_iter_impl, __unwrap_range_2};
use crate::lib::deque::__deque_iterator;
use crate::lib::hash_table::{
    HashNodeAction, HashNodeBindingInfo, HashNodeI32U32, HashNodeStatement, __hash_node_destructor,
};
use crate::lib::iterator::__wrap_iter;
use crate::lib::map::MapUsizeString;
use crate::lib::memory::{
    AllocationGuardRarityState, AllocatorDestroyRangeReverse, AllocatorTraitsStatementPtr, ProgramPtr,
    SharedPtrEmplaceVtable, SharedPtrPointerProgram, SharedPtrPointerVtableProgram, UniquePtrArgSpec,
    UniquePtrArrayUsize, UniquePtrBinding, UniquePtrBuilderSlot, UniquePtrGeneratorAdaptiveSelector,
    UniquePtrGeneratorSelector, UniquePtrGeneratorWeightedSelector, UniquePtrIdentifier,
    UniquePtrMutatorAdaptiveSelector, UniquePtrMutatorSelector, UniquePtrMutatorWeightedSelector, UniquePtrProgram,
    UniquePtrScope, UniquePtrStatement, UniquePtrStringValueTypeHit, UniquePtrU32HashValueTypeUsize,
    UniquePtrUsizeValueTypeUsize, __destruct_n, __shared_ptr_emplace, __shared_weak_count, __temporary_buffer_deleter,
    allocator, allocator_traits, construct_at, default_delete, shared_ptr_shared_ptr_default_delete, unique_ptr,
    unique_ptr_2,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::thread::thread;
use crate::lib::tree::{
    TreeNodeI32StringView, TreeNodeSelectorRegistryEntry, TreeNodeSelectorRegistryEntry_2,
    TreeNodeSelectorRegistryEntry_3, TreeNodeSignatureInfo, TreeNodeStringMapUsize, __tree_node,
    __tree_node_destructor,
};
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::typeinfo::type_info;
use crate::lib::utility::{
    PairStringBasicStringHit, __exception_guard_noexceptions, __make_exception_guard, pair, piecewise_construct_t,
};
use crate::lib::vector::vector;
use crate::opaque::ValueTypeHit;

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

impl allocator_traits<allocator<thread>> {
    #[inline]
    pub unsafe fn construct_thread(p1: allocator<thread>, __p: *mut thread, __args: *mut HarnessRunClosure) {
        __construct_at_run_closure(__p, __args);
    }
}

impl AllocatorTraitsStatementPtr {
    #[inline]
    pub unsafe fn construct_statement(
        p1: allocator<vector<*mut Statement, allocator<*mut Statement>>>,
        __p: *mut vector<*mut Statement, allocator<*mut Statement>>,
        __args: *mut vector<*mut Statement, allocator<*mut Statement>>,
    ) {
        __construct_at_statement(__p, __args);
    }
}

impl allocator_traits<allocator<TreeNodeStringMapUsize>> {
    #[inline]
    pub unsafe fn destroy_string_value_type(
        p1: allocator<TreeNodeStringMapUsize>,
        __p: *mut pair<string, MapUsizeString>,
    ) {
        __destroy_at(__p);
    }
}

impl allocator_traits<allocator<__tree_node<ValueTypeHit, PairStringBasicStringHit>>> {
    #[inline]
    pub unsafe fn destroy_string_value_type(
        p1: allocator<__tree_node<ValueTypeHit, PairStringBasicStringHit>>,
        __p: *mut PairStringBasicStringHit,
    ) {
        __destroy_at_2(__p);
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at_rarity_state(
    __location: *mut RarityState,
    params: *const RarityStateParams,
) -> *mut RarityState {
    RarityState::construct(__location, params);
    __location
}

#[inline]
pub unsafe fn construct_at_string_hash_value_type(
    __location: *mut HashNodeAction,
    __hash: usize,
    __na: allocator<HashNodeAction>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const string>,
    __args_3: tuple_0,
) -> *mut HashNodeAction {
    HashNodeAction::construct_action(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_string_value_type(
    __location: *mut TreeNodeStringMapUsize,
    __na: allocator<TreeNodeStringMapUsize>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const string>,
    __args_3: tuple_0,
) -> *mut TreeNodeStringMapUsize {
    TreeNodeStringMapUsize::construct_string_tuple_string(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_string_view(
    __location: *mut TreeNodeI32StringView,
    __na: allocator<TreeNodeI32StringView>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const string_view>,
    __args_3: tuple_0,
) -> *mut TreeNodeI32StringView {
    TreeNodeI32StringView::construct_string_view(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_string_tree_node(
    __location: *mut __tree_node<string, string>,
    __na: allocator<__tree_node<string, string>>,
    __args: string_view,
) -> *mut __tree_node<string, string> {
    __tree_node::<string, string>::construct(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_thread(__location: *mut thread, __f: *mut HarnessRunClosure) -> *mut thread {
    thread::construct_from_run_closure(__location, __f);
    __location
}

#[inline]
pub unsafe fn __construct_at_rarity_state_params(
    __location: *mut RarityState,
    __args: *const RarityStateParams,
) -> *mut RarityState {
    construct_at_rarity_state(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_i32(
    __location: *mut HashNodeAction,
    __args: i32,
    __args_2: allocator<HashNodeAction>,
    __args_3: piecewise_construct_t,
    __args_4: tuple_1<*const string>,
    __args_5: tuple_0,
) -> *mut HashNodeAction {
    construct_at_string_hash_value_type(__location, __args as usize, __args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_usize(
    __location: *mut HashNodeAction,
    __args: usize,
    __args_2: allocator<HashNodeAction>,
    __args_3: piecewise_construct_t,
    __args_4: tuple_1<*const string>,
    __args_5: tuple_0,
) -> *mut HashNodeAction {
    construct_at_string_hash_value_type(__location, __args, __args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_string_value_type(
    __location: *mut TreeNodeStringMapUsize,
    __args: allocator<TreeNodeStringMapUsize>,
    __args_2: piecewise_construct_t,
    __args_3: tuple_1<*const string>,
    __args_4: tuple_0,
) -> *mut TreeNodeStringMapUsize {
    construct_at_string_value_type(__location, __args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_string_view(
    __location: *mut TreeNodeI32StringView,
    __args: allocator<TreeNodeI32StringView>,
    __args_2: piecewise_construct_t,
    __args_3: tuple_1<*const string_view>,
    __args_4: tuple_0,
) -> *mut TreeNodeI32StringView {
    construct_at_string_view(__location, __args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_string_tree_node(
    __location: *mut __tree_node<string, string>,
    __args: allocator<__tree_node<string, string>>,
    __args_2: string_view,
) -> *mut __tree_node<string, string> {
    construct_at_string_tree_node(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_i8(
    __location: *mut pair<string, string>,
    __args: *const [i8; 7],
    __args_2: *const string,
) -> *mut pair<string, string> {
    construct_at::<pair<string, string>>(__location, pair::<string, string>::with_u1_i8_array_string(__args, __args_2))
}

#[inline]
pub unsafe fn __construct_at_i8_ref(
    __location: *mut pair<string, string>,
    __args: *const [i8; 9],
    __args_2: *mut string,
) -> *mut pair<string, string> {
    construct_at::<pair<string, string>>(
        __location,
        pair::<string, string>::with_u1_i8_array_string_ref(__args, __args_2),
    )
}

#[inline]
pub unsafe fn __construct_at_str(
    __location: *mut pair<string, string>,
    __args: *const i8,
    __args_2: *mut *const i8,
) -> *mut pair<string, string> {
    construct_at::<pair<string, string>>(__location, pair::<string, string>::with_u1_str_ref(__args, __args_2))
}

#[inline]
pub unsafe fn __construct_at_string(
    __location: *mut pair<string, string>,
    __args: *const string,
    __args_2: *mut string,
) -> *mut pair<string, string> {
    construct_at::<pair<string, string>>(__location, pair::<string, string>::with_u1_string_string(__args, __args_2))
}

#[inline]
pub unsafe fn __construct_at_run_closure(__location: *mut thread, __args: *mut HarnessRunClosure) -> *mut thread {
    construct_at_thread(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_statement(
    __location: *mut vector<*mut Statement, allocator<*mut Statement>>,
    __args: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> *mut vector<*mut Statement, allocator<*mut Statement>> {
    construct_at::<vector<*mut Statement, allocator<*mut Statement>>>(
        __location,
        vector::<*mut Statement, allocator<*mut Statement>>::new_copy(__args),
    )
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at(__loc: *mut pair<string, MapUsizeString>) {
    pair::<string, MapUsizeString>::destroy_string_map(__loc);
}

#[inline]
pub unsafe fn __destroy_at_2(__loc: *mut PairStringBasicStringHit) { PairStringBasicStringHit::destroy_hit(__loc); }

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
    pub unsafe fn new_program(
        __p: *mut Program,
        __d: shared_ptr_shared_ptr_default_delete<Program, Program>,
        __a: allocator<Program>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_VTABLE);
        this
    }
}

unsafe extern "C" fn shared_ptr_pointer_vtable_destroy(p0: *mut SharedPtrPointerProgram) {
    SharedPtrPointerProgram::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_vtable_delete(p0: *mut SharedPtrPointerProgram) {
    SharedPtrPointerProgram::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_vtable___on_zero_shared(p0: *mut SharedPtrPointerProgram) {
    SharedPtrPointerProgram::__on_zero_shared_2::<()>(p0)
}
unsafe extern "C" fn shared_ptr_pointer_vtable___get_deleter(
    p0: *const SharedPtrPointerProgram,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_vtable___on_zero_shared_weak(p0: *mut SharedPtrPointerProgram) {
    SharedPtrPointerProgram::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableProgram>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtableProgram {
            destroy: shared_ptr_pointer_vtable_destroy,
            delete: shared_ptr_pointer_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

impl __shared_ptr_emplace<RarityState> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<RarityState>, __args: *const RarityStateParams) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_VTABLE);
        allocator_traits::<allocator<RarityState>>::construct_rarity_state(
            allocator::<RarityState> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

unsafe extern "C" fn shared_ptr_emplace_vtable_destroy(p0: *mut __shared_ptr_emplace<RarityState>) {
    __shared_ptr_emplace::<RarityState>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_vtable_delete(p0: *mut __shared_ptr_emplace<RarityState>) {
    __shared_ptr_emplace::<RarityState>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<RarityState>) {
    __shared_ptr_emplace::<RarityState>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<RarityState>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_vtable___on_zero_shared_weak(p0: *mut __shared_ptr_emplace<RarityState>) {
    __shared_ptr_emplace::<RarityState>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<RarityState>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable::<RarityState> {
            destroy: shared_ptr_emplace_vtable_destroy,
            delete: shared_ptr_emplace_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_vtable___on_zero_shared_weak,
        },
    },));

#[inline]
pub unsafe fn eq(__x: ProgramPtr, __y: ProgramPtr) -> bool { __x.get() == __y.get() }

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
    let mut guard = rt::room!(
        __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<*const Tunable>, *mut *const Tunable>>
    );
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<*const Tunable>, *mut *const Tunable>>,
        AllocatorDestroyRangeReverse<allocator<*const Tunable>, *mut *const Tunable>,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverse::<allocator<*const Tunable>, *mut *const Tunable>::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<*const Tunable>>::construct_ptr_ptr(*__alloc, __first2, *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverse<allocator<*const Tunable>, *mut *const Tunable>>::__complete(&raw mut guard);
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
    let mut guard =
        rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<*mut Node>, *mut *mut Node>>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<*mut Node>, *mut *mut Node>>,
        AllocatorDestroyRangeReverse<allocator<*mut Node>, *mut *mut Node>,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverse::<allocator<*mut Node>, *mut *mut Node>::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<*mut Node>>::construct_ptr_2::<allocator<*mut Node>, Node, Statement>(
            *__alloc, __first2, *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverse<allocator<*mut Node>, *mut *mut Node>>::__complete(
        &raw mut guard,
    );
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_string_deque_iterator(
    __alloc: *mut allocator<string>,
    mut __first1: __deque_iterator<string, *mut string, *mut *mut string>,
    __last1: __deque_iterator<string, *mut string, *mut *mut string>,
    mut __first2: *mut string,
) -> *mut string {
    let mut destruct_first = __first2;
    let mut guard =
        rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<string>, *mut string>>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<string>, *mut string>>,
        AllocatorDestroyRangeReverse<allocator<string>, *mut string>,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverse::<allocator<string>, *mut string>::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while !deque::eq::<string>(__first1, __last1) {
        allocator_traits::<allocator<string>>::construct_allocator_8(*__alloc, __first2, __first1.deref());
        __deque_iterator::<string, *mut string, *mut *mut string>::inc::<21>(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverse<allocator<string>, *mut string>>::__complete(
        &raw mut guard,
    );
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_string_ptr(
    __alloc: *mut allocator<string>,
    mut __first1: *mut string,
    __last1: *mut string,
    mut __first2: *mut string,
) -> *mut string {
    let mut destruct_first = __first2;
    let mut guard =
        rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<string>, *mut string>>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<string>, *mut string>>,
        AllocatorDestroyRangeReverse<allocator<string>, *mut string>,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverse::<allocator<string>, *mut string>::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<string>>::construct_allocator_8(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverse<allocator<string>, *mut string>>::__complete(
        &raw mut guard,
    );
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
    __alloc: *mut allocator<string>,
    __first1: __wrap_iter<*mut string>,
    __last1: __wrap_iter<*mut string>,
    __first2: *mut string,
) -> *mut string {
    let unwrapped_range =
        __unwrap_range_2::<__wrap_iter<*mut string>, *mut string, __unwrap_iter_impl<__wrap_iter<*mut string>>>(
            __first1, __last1,
        );
    let result = __uninitialized_allocator_copy_impl_string_ptr(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter::<*mut string>(__first2),
    );
    __rewrap_iter::<*mut string, *mut string, __unwrap_iter_impl<*mut string>>(__first2, result)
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
        let mut guard =
            rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<thread>, *mut thread>>);
        __make_exception_guard::<
            __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<thread>, *mut thread>>,
            AllocatorDestroyRangeReverse<allocator<thread>, *mut thread>,
        >(
            &raw mut guard,
            AllocatorDestroyRangeReverse::<allocator<thread>, *mut thread>::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<thread>>::construct::<thread, *mut thread, (), false, (), (), false>(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<AllocatorDestroyRangeReverse<allocator<thread>, *mut thread>>::__complete(
            &raw mut guard,
        );
        __allocator_destroy(__alloc, __first, __last);
    }
}

impl unique_ptr_2<TreeNodeStringMapUsize, __tree_node_destructor<allocator<TreeNodeStringMapUsize>>> {
    #[inline]
    pub unsafe fn destroy_string_map(this: *mut Self) {
        Self::reset_string_value_type_value_type(this, std::ptr::null_mut::<TreeNodeStringMapUsize>());
    }

    #[inline]
    pub unsafe fn reset_string_value_type_value_type(this: *mut Self, __p: *mut TreeNodeStringMapUsize) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<TreeNodeStringMapUsize>>::call_string_2(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl UniquePtrStringValueTypeHit {
    #[inline]
    pub unsafe fn destroy_hit(this: *mut Self) {
        Self::reset_string_value_type_value_type(
            this,
            std::ptr::null_mut::<__tree_node<ValueTypeHit, PairStringBasicStringHit>>(),
        );
    }

    #[inline]
    pub unsafe fn reset_string_value_type_value_type(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeHit, PairStringBasicStringHit>,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node<ValueTypeHit, PairStringBasicStringHit>>>::call_hit(
                &raw mut (*this).__deleter,
                tmp,
            );
        }
    }
}

impl rt::Destroy for unique_ptr<CallMutator, default_delete<CallMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CallMutator, default_delete<CallMutator>>) {
        unique_ptr::<CallMutator, default_delete<CallMutator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CombineMutator, default_delete<CombineMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CombineMutator, default_delete<CombineMutator>>) {
        unique_ptr::<CombineMutator, default_delete<CombineMutator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DataflowReducer, default_delete<DataflowReducer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DataflowReducer, default_delete<DataflowReducer>>) {
        unique_ptr::<DataflowReducer, default_delete<DataflowReducer>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DuplicateMutator, default_delete<DuplicateMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DuplicateMutator, default_delete<DuplicateMutator>>) {
        unique_ptr::<DuplicateMutator, default_delete<DuplicateMutator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ExpressionMutator, default_delete<ExpressionMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExpressionMutator, default_delete<ExpressionMutator>>) {
        unique_ptr::<ExpressionMutator, default_delete<ExpressionMutator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ExpressionSimplifier, default_delete<ExpressionSimplifier>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExpressionSimplifier, default_delete<ExpressionSimplifier>>) {
        unique_ptr::<ExpressionSimplifier, default_delete<ExpressionSimplifier>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<FlagsStrategy, default_delete<FlagsStrategy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FlagsStrategy, default_delete<FlagsStrategy>>) {
        unique_ptr::<FlagsStrategy, default_delete<FlagsStrategy>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<FnGenerator, default_delete<FnGenerator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FnGenerator, default_delete<FnGenerator>>) {
        unique_ptr::<FnGenerator, default_delete<FnGenerator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<InputMutator, default_delete<InputMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<InputMutator, default_delete<InputMutator>>) {
        unique_ptr::<InputMutator, default_delete<InputMutator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<InsertMutator, default_delete<InsertMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<InsertMutator, default_delete<InsertMutator>>) {
        unique_ptr::<InsertMutator, default_delete<InsertMutator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ListTrimmer, default_delete<ListTrimmer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ListTrimmer, default_delete<ListTrimmer>>) {
        unique_ptr::<ListTrimmer, default_delete<ListTrimmer>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<NoneStrategy, default_delete<NoneStrategy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NoneStrategy, default_delete<NoneStrategy>>) {
        unique_ptr::<NoneStrategy, default_delete<NoneStrategy>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<OperationMutator, default_delete<OperationMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<OperationMutator, default_delete<OperationMutator>>) {
        unique_ptr::<OperationMutator, default_delete<OperationMutator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ProductiveSeeds, default_delete<ProductiveSeeds>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ProductiveSeeds, default_delete<ProductiveSeeds>>) {
        unique_ptr::<ProductiveSeeds, default_delete<ProductiveSeeds>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<RarityPartners, default_delete<RarityPartners>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RarityPartners, default_delete<RarityPartners>>) {
        unique_ptr::<RarityPartners, default_delete<RarityPartners>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<RaritySeeds, default_delete<RaritySeeds>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RaritySeeds, default_delete<RaritySeeds>>) {
        unique_ptr::<RaritySeeds, default_delete<RaritySeeds>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<RecencySeeds, default_delete<RecencySeeds>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RecencySeeds, default_delete<RecencySeeds>>) {
        unique_ptr::<RecencySeeds, default_delete<RecencySeeds>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<RemoveMutator, default_delete<RemoveMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RemoveMutator, default_delete<RemoveMutator>>) {
        unique_ptr::<RemoveMutator, default_delete<RemoveMutator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ReorderMutator, default_delete<ReorderMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ReorderMutator, default_delete<ReorderMutator>>) {
        unique_ptr::<ReorderMutator, default_delete<ReorderMutator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<SpliceMutator, default_delete<SpliceMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SpliceMutator, default_delete<SpliceMutator>>) {
        unique_ptr::<SpliceMutator, default_delete<SpliceMutator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<StatementRemover, default_delete<StatementRemover>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StatementRemover, default_delete<StatementRemover>>) {
        unique_ptr::<StatementRemover, default_delete<StatementRemover>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TournamentSeeds, default_delete<TournamentSeeds>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TournamentSeeds, default_delete<TournamentSeeds>>) {
        unique_ptr::<TournamentSeeds, default_delete<TournamentSeeds>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Truncator, default_delete<Truncator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Truncator, default_delete<Truncator>>) {
        unique_ptr::<Truncator, default_delete<Truncator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<UniformPartners, default_delete<UniformPartners>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<UniformPartners, default_delete<UniformPartners>>) {
        unique_ptr::<UniformPartners, default_delete<UniformPartners>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<UniformSeeds, default_delete<UniformSeeds>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<UniformSeeds, default_delete<UniformSeeds>>) {
        unique_ptr::<UniformSeeds, default_delete<UniformSeeds>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Unwrapper, default_delete<Unwrapper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Unwrapper, default_delete<Unwrapper>>) {
        unique_ptr::<Unwrapper, default_delete<Unwrapper>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<WrapMutator, default_delete<WrapMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WrapMutator, default_delete<WrapMutator>>) {
        unique_ptr::<WrapMutator, default_delete<WrapMutator>>::destroy::<(), (), ()>(this)
    }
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

impl rt::Destroy for unique_ptr<AmplifyStrategy, default_delete<AmplifyStrategy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AmplifyStrategy, default_delete<AmplifyStrategy>>) {
        unique_ptr::<AmplifyStrategy, default_delete<AmplifyStrategy>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Corpus, default_delete<Corpus>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Corpus, default_delete<Corpus>>) {
        unique_ptr::<Corpus, default_delete<Corpus>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<CoverageMap, default_delete<CoverageMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CoverageMap, default_delete<CoverageMap>>) {
        unique_ptr::<CoverageMap, default_delete<CoverageMap>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<DataChannel, default_delete<DataChannel>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DataChannel, default_delete<DataChannel>>) {
        unique_ptr::<DataChannel, default_delete<DataChannel>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<Environment, default_delete<Environment>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Environment, default_delete<Environment>>) {
        unique_ptr::<Environment, default_delete<Environment>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<ExploreMutator, default_delete<ExploreMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExploreMutator, default_delete<ExploreMutator>>) {
        unique_ptr::<ExploreMutator, default_delete<ExploreMutator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<FeatureWeights, default_delete<FeatureWeights>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FeatureWeights, default_delete<FeatureWeights>>) {
        unique_ptr::<FeatureWeights, default_delete<FeatureWeights>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<Generator, default_delete<Generator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Generator, default_delete<Generator>>) {
        unique_ptr::<Generator, default_delete<Generator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<GeneratorSet, default_delete<GeneratorSet>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GeneratorSet, default_delete<GeneratorSet>>) {
        unique_ptr::<GeneratorSet, default_delete<GeneratorSet>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<Minimizer, default_delete<Minimizer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Minimizer, default_delete<Minimizer>>) {
        unique_ptr::<Minimizer, default_delete<Minimizer>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<Mutator, default_delete<Mutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Mutator, default_delete<Mutator>>) {
        unique_ptr::<Mutator, default_delete<Mutator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<MutatorSet, default_delete<MutatorSet>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MutatorSet, default_delete<MutatorSet>>) {
        unique_ptr::<MutatorSet, default_delete<MutatorSet>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<ProbingMutator, default_delete<ProbingMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ProbingMutator, default_delete<ProbingMutator>>) {
        unique_ptr::<ProbingMutator, default_delete<ProbingMutator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Program, default_delete<Program>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Program, default_delete<Program>>) {
        unique_ptr::<Program, default_delete<Program>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<Reducer, default_delete<Reducer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Reducer, default_delete<Reducer>>) {
        unique_ptr::<Reducer, default_delete<Reducer>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ReprlChild, default_delete<ReprlChild>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ReprlChild, default_delete<ReprlChild>>) {
        unique_ptr::<ReprlChild, default_delete<ReprlChild>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<ScriptRunner, default_delete<ScriptRunner>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ScriptRunner, default_delete<ScriptRunner>>) {
        unique_ptr::<ScriptRunner, default_delete<ScriptRunner>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrProgram {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrProgram) { UniquePtrProgram::destroy::<*const Program, (), ()>(this) }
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

impl rt::Destroy for unique_ptr<SyntaxChecker, default_delete<SyntaxChecker>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SyntaxChecker, default_delete<SyntaxChecker>>) {
        unique_ptr::<SyntaxChecker, default_delete<SyntaxChecker>>::destroy_2::<()>(this)
    }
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

impl rt::Destroy for unique_ptr<Worker, default_delete<Worker>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Worker, default_delete<Worker>>) {
        unique_ptr::<Worker, default_delete<Worker>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrBinding {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBinding) { UniquePtrBinding::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrScope) { UniquePtrScope::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr<ScopeAnalysis, default_delete<ScopeAnalysis>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ScopeAnalysis, default_delete<ScopeAnalysis>>) {
        unique_ptr::<ScopeAnalysis, default_delete<ScopeAnalysis>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<Tree, default_delete<Tree>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Tree, default_delete<Tree>>) {
        unique_ptr::<Tree, default_delete<Tree>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrIdentifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIdentifier) { UniquePtrIdentifier::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStatement) { UniquePtrStatement::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr_2<HashNodeAction, __hash_node_destructor<allocator<HashNodeAction>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeAction, __hash_node_destructor<allocator<HashNodeAction>>>) {
        <unique_ptr_2<HashNodeAction, __hash_node_destructor<allocator<HashNodeAction>>>>::destroy_6(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>>,
    ) {
        <unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeI32U32, __hash_node_destructor<allocator<HashNodeI32U32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeI32U32, __hash_node_destructor<allocator<HashNodeI32U32>>>) {
        <unique_ptr_2<HashNodeI32U32, __hash_node_destructor<allocator<HashNodeI32U32>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrU32HashValueTypeUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32HashValueTypeUsize) { UniquePtrU32HashValueTypeUsize::destroy_3(this) }
}

impl rt::Destroy for unique_ptr_2<HashNodeStatement, __hash_node_destructor<allocator<HashNodeStatement>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeStatement, __hash_node_destructor<allocator<HashNodeStatement>>>,
    ) {
        <unique_ptr_2<HashNodeStatement, __hash_node_destructor<allocator<HashNodeStatement>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy
    for unique_ptr_2<TreeNodeSelectorRegistryEntry, __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeSelectorRegistryEntry,
            __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeSelectorRegistryEntry, __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry>>>>::destroy_4(this)
    }
}

impl rt::Destroy
    for unique_ptr_2<
        TreeNodeSelectorRegistryEntry_2,
        __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_2>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeSelectorRegistryEntry_2,
            __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_2>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodeSelectorRegistryEntry_2,
            __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_2>>,
        >>::destroy_4(this)
    }
}

impl rt::Destroy
    for unique_ptr_2<
        TreeNodeSelectorRegistryEntry_3,
        __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_3>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeSelectorRegistryEntry_3,
            __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_3>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodeSelectorRegistryEntry_3,
            __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_3>>,
        >>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeStringMapUsize, __tree_node_destructor<allocator<TreeNodeStringMapUsize>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeStringMapUsize, __tree_node_destructor<allocator<TreeNodeStringMapUsize>>>,
    ) {
        <unique_ptr_2<TreeNodeStringMapUsize, __tree_node_destructor<allocator<TreeNodeStringMapUsize>>>>::destroy_string_map(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeHit {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeHit) { UniquePtrStringValueTypeHit::destroy_hit(this) }
}

impl rt::Destroy for unique_ptr_2<TreeNodeI32StringView, __tree_node_destructor<allocator<TreeNodeI32StringView>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeI32StringView, __tree_node_destructor<allocator<TreeNodeI32StringView>>>,
    ) {
        <unique_ptr_2<TreeNodeI32StringView, __tree_node_destructor<allocator<TreeNodeI32StringView>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeSignatureInfo, __tree_node_destructor<allocator<TreeNodeSignatureInfo>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeSignatureInfo, __tree_node_destructor<allocator<TreeNodeSignatureInfo>>>,
    ) {
        <unique_ptr_2<TreeNodeSignatureInfo, __tree_node_destructor<allocator<TreeNodeSignatureInfo>>>>::destroy::<()>(
            this,
        )
    }
}

impl rt::Destroy for UniquePtrUsizeValueTypeUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeValueTypeUsize) { UniquePtrUsizeValueTypeUsize::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr_2<pair<BuilderSlot, *mut Statement>, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<pair<BuilderSlot, *mut Statement>, *mut __destruct_n>) {
        <unique_ptr_2<pair<BuilderSlot, *mut Statement>, *mut __destruct_n>>::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrBuilderSlot {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBuilderSlot) { UniquePtrBuilderSlot::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr<TupleThreadStructRunClosure, default_delete<TupleThreadStructRunClosure>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TupleThreadStructRunClosure, default_delete<TupleThreadStructRunClosure>>) {
        unique_ptr::<TupleThreadStructRunClosure, default_delete<TupleThreadStructRunClosure>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<TupleThreadStructLaunchClosure, default_delete<TupleThreadStructLaunchClosure>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TupleThreadStructLaunchClosure, default_delete<TupleThreadStructLaunchClosure>>,
    ) {
        unique_ptr::<TupleThreadStructLaunchClosure, default_delete<TupleThreadStructLaunchClosure>>::destroy_2::<()>(
            this,
        )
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

impl rt::Destroy for unique_ptr_2<u32, __temporary_buffer_deleter<u32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<u32, __temporary_buffer_deleter<u32>>) {
        <unique_ptr_2<u32, __temporary_buffer_deleter<u32>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrArrayUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayUsize) { UniquePtrArrayUsize::destroy(this) }
}

#[inline]
pub unsafe fn make_unique_u32(
    __args: *const i8,
    __args_2: *mut *const i8,
    __args_3: *mut f64,
    __args_4: *mut u32,
    __args_5: *mut Option<
        unsafe fn(*mut GenContext, *mut CodeGen, *mut vector<*mut Statement, allocator<*mut Statement>>) -> bool,
    >,
) -> unique_ptr<FnGenerator, default_delete<FnGenerator>> {
    rt::temp!(t, string);
    let p = rt::operator_new(size_of::<FnGenerator>()) as *mut FnGenerator;
    *t.p() = string::with_s(__args, rt::zeroed!(allocator<i8>));
    FnGenerator::construct(p, t.live(), string_view::from_s(*__args_2), *__args_3, *__args_4, *__args_5);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_string(
    __args: *const [i8; 10],
    __args_2: *const [i8; 62],
    __args_3: *mut i32,
    __args_4: *mut vector<string, allocator<string>>,
    __args_5: *mut bool,
) -> unique_ptr<InsertMutator, default_delete<InsertMutator>> {
    rt::temp!(t, string);
    rt::temp!(t_2, vector<string, allocator<string>>);
    let p = rt::operator_new(size_of::<InsertMutator>()) as *mut InsertMutator;
    *t.p() = string::with_s(__args as *const i8, rt::zeroed!(allocator<i8>));
    InsertMutator::construct(
        p,
        t.live(),
        string_view::from_s(__args_2 as *const i8),
        *__args_3 as f64,
        {
            *t_2.p() = vector::<string, allocator<string>>::new_move(__args_4);
            t_2.live()
        },
        *__args_5,
        1,
        2,
        false,
        1,
        false,
    );
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_bool(
    __args: *const [i8; 7],
    __args_2: *const [i8; 65],
    __args_3: *mut i32,
    __args_4: *mut vector<string, allocator<string>>,
    __args_5: *mut bool,
    __args_6: *mut i32,
    __args_7: *mut i32,
    __args_8: *mut bool,
    __args_9: *mut i32,
    __args_10: *mut bool,
) -> unique_ptr<InsertMutator, default_delete<InsertMutator>> {
    rt::temp!(t, string);
    rt::temp!(t_2, vector<string, allocator<string>>);
    let p = rt::operator_new(size_of::<InsertMutator>()) as *mut InsertMutator;
    *t.p() = string::with_s(__args as *const i8, rt::zeroed!(allocator<i8>));
    InsertMutator::construct(
        p,
        t.live(),
        string_view::from_s(__args_2 as *const i8),
        *__args_3 as f64,
        {
            *t_2.p() = vector::<string, allocator<string>>::new_move(__args_4);
            t_2.live()
        },
        *__args_5,
        *__args_6,
        *__args_7,
        *__args_8,
        *__args_9,
        *__args_10,
    );
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_0(
    __args: *const [i8; 8],
    __args_2: *const [i8; 37],
    __args_3: *mut i32,
    __args_4: *mut vector<string, allocator<string>>,
    __args_5: *mut bool,
    __args_6: *mut i32,
    __args_7: *mut i32,
    __args_8: *mut bool,
    __args_9: *mut i32,
) -> unique_ptr<InsertMutator, default_delete<InsertMutator>> {
    rt::temp!(t, string);
    rt::temp!(t_2, vector<string, allocator<string>>);
    let p = rt::operator_new(size_of::<InsertMutator>()) as *mut InsertMutator;
    *t.p() = string::with_s(__args as *const i8, rt::zeroed!(allocator<i8>));
    InsertMutator::construct(
        p,
        t.live(),
        string_view::from_s(__args_2 as *const i8),
        *__args_3 as f64,
        {
            *t_2.p() = vector::<string, allocator<string>>::new_move(__args_4);
            t_2.live()
        },
        *__args_5,
        *__args_6,
        *__args_7,
        *__args_8,
        *__args_9,
        false,
    );
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique(
    __args: *mut UniquePtrProgram,
    __args_2: *mut UniquePtrProgram,
) -> unique_ptr<Corpus, default_delete<Corpus>> {
    let p = rt::operator_new(size_of::<Corpus>()) as *mut Corpus;
    Corpus::construct(p, UniquePtrProgram::new_move(__args), UniquePtrProgram::new_move(__args_2));
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_fuzzer(fuzzer: *mut Fuzzer, id: i32) -> unique_ptr<Worker, default_delete<Worker>> {
    let p = rt::operator_new(size_of::<Worker>()) as *mut Worker;
    Worker::construct(p, fuzzer, id);
    unique_ptr::with_p(p)
}
