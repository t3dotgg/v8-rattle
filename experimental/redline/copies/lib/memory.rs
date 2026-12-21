// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/assume_aligned.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/shared_ptr.h, third_party/libc++/src/include/__memory/uninitialized_algorithms.h, third_party/libc++/src/include/__memory/unique_ptr.h

use std::marker::PhantomData;
use std::ptr;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::v8_runtime::{SyntaxChecker, SyntaxCheckerImpl};
use crate::experimental::redline::commands::roundtrip_command::{FileResult, HarnessRunClosure};
use crate::experimental::redline::copies::lib::tuple::{TupleThreadStructLaunchClosure, TupleThreadStructRunClosure};
use crate::experimental::redline::core_::builder::BuilderSlot;
use crate::experimental::redline::core_::environment::{
    BuiltinGlobal, BuiltinType, DiscoveredApi, EnumList, Environment, OptionsBag,
};
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::corpus::corpus::{
    Corpus, ProductiveSeeds, RarityPartners, RaritySeeds, RarityState, RarityStateParams, RecencySeeds,
    TournamentSeeds, UniformPartners, UniformSeeds,
};
use crate::experimental::redline::corpus::feature_weights::FeatureWeights;
use crate::experimental::redline::engine::amplifier::{
    AmplifyStrategy, AmplifyStrategyInfo, FlagsStrategy, NoneStrategy, Rule,
};
use crate::experimental::redline::engine::fuzzer::{Fuzzer, TargetFlagEntry, Worker};
use crate::experimental::redline::exec::coverage::CoverageMap;
use crate::experimental::redline::exec::reprl::{DataChannel, ReprlChild};
use crate::experimental::redline::exec::runner::ScriptRunner;
use crate::experimental::redline::fast::ast::{Identifier, Statement};
use crate::experimental::redline::fast::scope::{Binding, Scope, ScopeAnalysis};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::CodeGen;
use crate::experimental::redline::generators::generator::{GenContext, Generator, GeneratorSet};
use crate::experimental::redline::generators::generators::FnGenerator;
use crate::experimental::redline::generators::wasm_module::WasmSignature;
use crate::experimental::redline::minimizer::minimizer::{
    DataflowReducer, ExpressionSimplifier, ListTrimmer, Minimizer, MinimizerOptions, Reducer, StatementRemover,
    Truncator, Unwrapper,
};
use crate::experimental::redline::mutators::explore::{ExploreArg, ExploreMutator, ExploreProbe};
use crate::experimental::redline::mutators::mutator::{Mutator, MutatorSet};
use crate::experimental::redline::mutators::mutators::{
    CallMutator, CombineMutator, DuplicateMutator, ExpressionMutator, InputMutator, InsertMutator, OperationMutator,
    RemoveMutator, ReorderMutator, SpliceMutator, WrapMutator,
};
use crate::experimental::redline::mutators::probing::{Hit, ProbingMutator};
use crate::imports::__get_deleter;
use crate::lib::deque::{__deque_iterator, eq};
use crate::lib::hash_table::{
    HashNodeAction, HashNodeBindingInfo, HashNodeI32U32, HashNodeStatement, __hash_node, __hash_node_destructor,
};
use crate::lib::memory::{
    AllocationGuardRarityState, AllocatorDestroyRangeReverse, ProgramPtr, SharedPtrEmplaceVtable,
    SharedPtrPointerProgram, SharedPtrPointerVtableProgram, UniquePtrArgSpec, UniquePtrBinding, UniquePtrBuilderSlot,
    UniquePtrGeneratorAdaptiveSelector, UniquePtrGeneratorSelector, UniquePtrGeneratorWeightedSelector,
    UniquePtrIdentifier, UniquePtrMutatorAdaptiveSelector, UniquePtrMutatorSelector, UniquePtrMutatorWeightedSelector,
    UniquePtrProgram, UniquePtrScope, UniquePtrStatement, UniquePtrStringValueTypeHit, UniquePtrU32HashValueTypeUsize,
    UniquePtrUsizeValueTypeUsize, __destruct_n, __shared_ptr_emplace, __shared_weak_count, __temporary_buffer_deleter,
    allocator, allocator_traits, construct_at_with_value, default_delete, shared_ptr_shared_ptr_default_delete,
    unique_ptr, unique_ptr_2,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::thread::thread;
use crate::lib::tree::{
    TreeNodeI32StringView, TreeNodeSelectorRegistryEntry, TreeNodeSelectorRegistryEntry_2,
    TreeNodeSelectorRegistryEntry_3, TreeNodeSignatureInfo, TreeNodeStringMapUsize, __tree_node,
    __tree_node_destructor,
};
use crate::lib::typeinfo::type_info;
use crate::lib::utility::{
    PairStringBasicStringHit, PairU32ConstUsize, PairUsizeConstUsize, __exception_guard_noexceptions,
    __make_exception_guard, pair,
};
use crate::lib::vector::vector;
use crate::opaque::{HashValueTypeUsizeU32, ValueTypeHit, ValueTypeUsize};
use rt::{Place as _, Ptr, Text as _};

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
    unsafe fn destroy(this: *mut AllocationGuardRarityState) { AllocationGuardRarityState::destroy(&*this) }
}

// construct_at

#[inline]
pub unsafe fn construct_at_rarity_state(
    __location: Ptr<RarityState>,
    params: Ptr<RarityStateParams>,
) -> Ptr<RarityState> {
    __location.construct(params);
    __location
}

#[inline]
pub unsafe fn construct_at_gen_context(__location: Ptr<GenContext>, p1: Ptr<GenContext>) -> Ptr<GenContext> {
    __location.construct_move(p1);
    __location
}

#[inline]
pub unsafe fn construct_at_thread(__location: Ptr<thread>, __f: Ptr<HarnessRunClosure>) -> Ptr<thread> {
    __location.construct_from_run_closure(__f);
    __location
}

#[inline]
pub unsafe fn __construct_at_rarity_state(
    __location: Ptr<RarityState>,
    __args: Ptr<RarityStateParams>,
) -> Ptr<RarityState> {
    construct_at_rarity_state(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_rule(__location: Ptr<Rule>, __args: Ptr<Rule>) -> Ptr<Rule> {
    construct_at_with_value(__location, Rule::new_move(__args))
}

#[inline]
pub unsafe fn __construct_at_builtin_global(
    __location: Ptr<BuiltinGlobal>,
    __args: Ptr<BuiltinGlobal>,
) -> Ptr<BuiltinGlobal> {
    construct_at_with_value(__location, BuiltinGlobal::new_move(__args))
}

#[inline]
pub unsafe fn __construct_at_builtin_type(__location: Ptr<BuiltinType>, __args: Ptr<BuiltinType>) -> Ptr<BuiltinType> {
    construct_at_with_value(__location, BuiltinType::new_move(__args))
}

#[inline]
pub unsafe fn __construct_at_explore_arg(__location: Ptr<ExploreArg>, __args: Ptr<ExploreArg>) -> Ptr<ExploreArg> {
    construct_at_with_value(__location, ExploreArg::new_move(__args))
}

#[inline]
pub unsafe fn __construct_at_gen_context(__location: Ptr<GenContext>, __args: Ptr<GenContext>) -> Ptr<GenContext> {
    construct_at_gen_context(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_json_value(__location: Ptr<JsonValue>, __args: Ptr<JsonValue>) -> Ptr<JsonValue> {
    construct_at_with_value(__location, JsonValue::new_move(__args))
}

#[inline]
pub unsafe fn __construct_at_wasm_signature(
    __location: Ptr<WasmSignature>,
    __args: Ptr<WasmSignature>,
) -> Ptr<WasmSignature> {
    construct_at_with_value(__location, WasmSignature::new_move(__args))
}

#[inline]
pub unsafe fn __construct_at_string(
    __location: Ptr<pair<string, JsonValue>>,
    __args: Ptr<pair<string, JsonValue>>,
) -> Ptr<pair<string, JsonValue>> {
    construct_at_with_value(__location, pair::<string, JsonValue>::new_copy_string_basic_string(__args))
}

#[inline]
pub unsafe fn __construct_at_thread(__location: Ptr<thread>, __args: Ptr<HarnessRunClosure>) -> Ptr<thread> {
    construct_at_thread(__location, __args)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_file_result(__loc: Ptr<FileResult>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_hit(__loc: Ptr<Hit>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_rarity_state(__loc: Ptr<RarityState>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_rule(__loc: Ptr<Rule>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_amplify_strategy_info(__loc: Ptr<AmplifyStrategyInfo>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_builtin_global(__loc: Ptr<BuiltinGlobal>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_builtin_type(__loc: Ptr<BuiltinType>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_discovered_api(__loc: Ptr<DiscoveredApi>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_enum_list(__loc: Ptr<EnumList>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_explore_arg(__loc: Ptr<ExploreArg>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_explore_probe(__loc: Ptr<ExploreProbe>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_target_flag_entry(__loc: Ptr<TargetFlagEntry>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_gen_context(__loc: Ptr<GenContext>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_json_value(__loc: Ptr<JsonValue>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_options_bag(__loc: Ptr<OptionsBag>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_wasm_signature(__loc: Ptr<WasmSignature>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_binding(__loc: Ptr<Binding>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_scope(__loc: Ptr<Scope>) { __loc.destroy(); }

impl SharedPtrPointerProgram {
    #[inline]
    pub unsafe fn new_program(
        __p: Ptr<Program>,
        __d: shared_ptr_shared_ptr_default_delete<Program, Program>,
        __a: allocator<Program>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_VTABLE));
        this
    }
}

unsafe extern "C" fn shared_ptr_pointer_vtable_destroy(p0: *mut SharedPtrPointerProgram) { (*p0).destroy() }
unsafe extern "C" fn shared_ptr_pointer_vtable_delete(p0: *mut SharedPtrPointerProgram) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_vtable___on_zero_shared(p0: *mut SharedPtrPointerProgram) {
    (*p0).__on_zero_shared::<()>()
}
unsafe extern "C" fn shared_ptr_pointer_vtable___get_deleter(
    p0: *const SharedPtrPointerProgram,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_vtable___on_zero_shared_weak(p0: *mut SharedPtrPointerProgram) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableProgram>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrPointerVtableProgram {
            destroy: shared_ptr_pointer_vtable_destroy,
            delete: shared_ptr_pointer_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_vtable___on_zero_shared_weak,
            _of: PhantomData,
        },
    },));

impl __shared_ptr_emplace<RarityState> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<RarityState>, __args: Ptr<RarityStateParams>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_VTABLE));
        allocator_traits::<allocator<RarityState>>::construct_with_arg::<_, Ptr<RarityStateParams>, _, _, 0, 0, false>(
            allocator::<RarityState> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
        );
    }
}

unsafe extern "C" fn shared_ptr_emplace_vtable_destroy(p0: *mut __shared_ptr_emplace<RarityState>) { (*p0).destroy() }
unsafe extern "C" fn shared_ptr_emplace_vtable_delete(p0: *mut __shared_ptr_emplace<RarityState>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<RarityState>) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<RarityState>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_vtable___on_zero_shared_weak(p0: *mut __shared_ptr_emplace<RarityState>) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<RarityState>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrEmplaceVtable::<RarityState> {
            destroy: shared_ptr_emplace_vtable_destroy,
            delete: shared_ptr_emplace_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_vtable___on_zero_shared_weak,
        },
    },));

impl ProgramPtr {
    #[inline]
    pub unsafe fn assign_shared_ptr_copy(&self, __r: Self) -> Ptr<Self> {
        Ptr::to(&mut rt::scoped(Self::from_shared_ptr_copy_2(__r)).0).swap(self.p());
        self.p()
    }
}

/// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
///
/// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
/// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl(
    __alloc: Ptr<allocator<string>>,
    __first1: __deque_iterator<string>,
    __last1: __deque_iterator<string>,
    mut __first2: Ptr<string>,
) -> Ptr<string> {
    let mut destruct_first = __first2;
    rt::local!(__exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<string>, Ptr<string>>>, mut guard = __make_exception_guard::<AllocatorDestroyRangeReverse<allocator<string>, Ptr<string>>, __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<string>, Ptr<string>>>>(AllocatorDestroyRangeReverse::new(__alloc, destruct_first.p(), __first2.p())));
    while !eq(__first1, __last1) {
        allocator_traits::<allocator<string>>::construct_with_arg::<_, Ptr<string>, _, _, 0, 0, false>(
            *__alloc,
            __first2,
            __first1.deref(),
        );
        __first1.inc::<21>();
        __first2 = __first2.add(1);
    }
    guard.__complete();
    __first2
}

impl default_delete<CallMutator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CallMutator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CombineMutator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CombineMutator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DataflowReducer> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DataflowReducer>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DuplicateMutator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DuplicateMutator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ExpressionMutator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ExpressionMutator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ExpressionSimplifier> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ExpressionSimplifier>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<FlagsStrategy> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<FlagsStrategy>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<FnGenerator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<FnGenerator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<InputMutator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<InputMutator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<InsertMutator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<InsertMutator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ListTrimmer> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ListTrimmer>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<NoneStrategy> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<NoneStrategy>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<OperationMutator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<OperationMutator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ProductiveSeeds> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ProductiveSeeds>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<RarityPartners> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<RarityPartners>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<RaritySeeds> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<RaritySeeds>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<RecencySeeds> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<RecencySeeds>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<RemoveMutator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<RemoveMutator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ReorderMutator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ReorderMutator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<SpliceMutator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SpliceMutator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<StatementRemover> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<StatementRemover>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TournamentSeeds> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TournamentSeeds>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Truncator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Truncator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<UniformPartners> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<UniformPartners>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<UniformSeeds> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<UniformSeeds>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Unwrapper> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Unwrapper>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<WrapMutator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<WrapMutator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<AmplifyStrategy> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AmplifyStrategy>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Corpus> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Corpus>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<CoverageMap> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CoverageMap>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<DataChannel> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DataChannel>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<Environment> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Environment>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<ExploreMutator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ExploreMutator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<FeatureWeights> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<FeatureWeights>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<Generator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Generator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<GeneratorSet> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<GeneratorSet>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<Minimizer> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Minimizer>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<Mutator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Mutator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<MutatorSet> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MutatorSet>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<ProbingMutator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ProbingMutator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Program> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Program>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<Reducer> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Reducer>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ReprlChild> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ReprlChild>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<ScriptRunner> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ScriptRunner>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<SyntaxCheckerImpl> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SyntaxCheckerImpl>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<SyntaxChecker> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SyntaxChecker>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<Worker> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Worker>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<ScopeAnalysis> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ScopeAnalysis>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<Tree> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Tree>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<TupleThreadStructRunClosure> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TupleThreadStructRunClosure>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<TupleThreadStructLaunchClosure> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TupleThreadStructLaunchClosure>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl rt::Destroy for unique_ptr<CallMutator, default_delete<CallMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CallMutator, default_delete<CallMutator>>) {
        unique_ptr::<CallMutator, default_delete<CallMutator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CombineMutator, default_delete<CombineMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CombineMutator, default_delete<CombineMutator>>) {
        unique_ptr::<CombineMutator, default_delete<CombineMutator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DataflowReducer, default_delete<DataflowReducer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DataflowReducer, default_delete<DataflowReducer>>) {
        unique_ptr::<DataflowReducer, default_delete<DataflowReducer>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DuplicateMutator, default_delete<DuplicateMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DuplicateMutator, default_delete<DuplicateMutator>>) {
        unique_ptr::<DuplicateMutator, default_delete<DuplicateMutator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ExpressionMutator, default_delete<ExpressionMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExpressionMutator, default_delete<ExpressionMutator>>) {
        unique_ptr::<ExpressionMutator, default_delete<ExpressionMutator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ExpressionSimplifier, default_delete<ExpressionSimplifier>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExpressionSimplifier, default_delete<ExpressionSimplifier>>) {
        unique_ptr::<ExpressionSimplifier, default_delete<ExpressionSimplifier>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<FlagsStrategy, default_delete<FlagsStrategy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FlagsStrategy, default_delete<FlagsStrategy>>) {
        unique_ptr::<FlagsStrategy, default_delete<FlagsStrategy>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<FnGenerator, default_delete<FnGenerator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FnGenerator, default_delete<FnGenerator>>) {
        unique_ptr::<FnGenerator, default_delete<FnGenerator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<InputMutator, default_delete<InputMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<InputMutator, default_delete<InputMutator>>) {
        unique_ptr::<InputMutator, default_delete<InputMutator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<InsertMutator, default_delete<InsertMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<InsertMutator, default_delete<InsertMutator>>) {
        unique_ptr::<InsertMutator, default_delete<InsertMutator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ListTrimmer, default_delete<ListTrimmer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ListTrimmer, default_delete<ListTrimmer>>) {
        unique_ptr::<ListTrimmer, default_delete<ListTrimmer>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<NoneStrategy, default_delete<NoneStrategy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NoneStrategy, default_delete<NoneStrategy>>) {
        unique_ptr::<NoneStrategy, default_delete<NoneStrategy>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<OperationMutator, default_delete<OperationMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<OperationMutator, default_delete<OperationMutator>>) {
        unique_ptr::<OperationMutator, default_delete<OperationMutator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ProductiveSeeds, default_delete<ProductiveSeeds>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ProductiveSeeds, default_delete<ProductiveSeeds>>) {
        unique_ptr::<ProductiveSeeds, default_delete<ProductiveSeeds>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<RarityPartners, default_delete<RarityPartners>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RarityPartners, default_delete<RarityPartners>>) {
        unique_ptr::<RarityPartners, default_delete<RarityPartners>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<RaritySeeds, default_delete<RaritySeeds>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RaritySeeds, default_delete<RaritySeeds>>) {
        unique_ptr::<RaritySeeds, default_delete<RaritySeeds>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<RecencySeeds, default_delete<RecencySeeds>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RecencySeeds, default_delete<RecencySeeds>>) {
        unique_ptr::<RecencySeeds, default_delete<RecencySeeds>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<RemoveMutator, default_delete<RemoveMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RemoveMutator, default_delete<RemoveMutator>>) {
        unique_ptr::<RemoveMutator, default_delete<RemoveMutator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ReorderMutator, default_delete<ReorderMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ReorderMutator, default_delete<ReorderMutator>>) {
        unique_ptr::<ReorderMutator, default_delete<ReorderMutator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<SpliceMutator, default_delete<SpliceMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SpliceMutator, default_delete<SpliceMutator>>) {
        unique_ptr::<SpliceMutator, default_delete<SpliceMutator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StatementRemover, default_delete<StatementRemover>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StatementRemover, default_delete<StatementRemover>>) {
        unique_ptr::<StatementRemover, default_delete<StatementRemover>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TournamentSeeds, default_delete<TournamentSeeds>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TournamentSeeds, default_delete<TournamentSeeds>>) {
        unique_ptr::<TournamentSeeds, default_delete<TournamentSeeds>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Truncator, default_delete<Truncator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Truncator, default_delete<Truncator>>) {
        unique_ptr::<Truncator, default_delete<Truncator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<UniformPartners, default_delete<UniformPartners>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<UniformPartners, default_delete<UniformPartners>>) {
        unique_ptr::<UniformPartners, default_delete<UniformPartners>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<UniformSeeds, default_delete<UniformSeeds>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<UniformSeeds, default_delete<UniformSeeds>>) {
        unique_ptr::<UniformSeeds, default_delete<UniformSeeds>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Unwrapper, default_delete<Unwrapper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Unwrapper, default_delete<Unwrapper>>) {
        unique_ptr::<Unwrapper, default_delete<Unwrapper>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<WrapMutator, default_delete<WrapMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WrapMutator, default_delete<WrapMutator>>) {
        unique_ptr::<WrapMutator, default_delete<WrapMutator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrGeneratorAdaptiveSelector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrGeneratorAdaptiveSelector) {
        UniquePtrGeneratorAdaptiveSelector::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrMutatorAdaptiveSelector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMutatorAdaptiveSelector) {
        UniquePtrMutatorAdaptiveSelector::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<AmplifyStrategy, default_delete<AmplifyStrategy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AmplifyStrategy, default_delete<AmplifyStrategy>>) {
        unique_ptr::<AmplifyStrategy, default_delete<AmplifyStrategy>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Corpus, default_delete<Corpus>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Corpus, default_delete<Corpus>>) {
        unique_ptr::<Corpus, default_delete<Corpus>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CoverageMap, default_delete<CoverageMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CoverageMap, default_delete<CoverageMap>>) {
        unique_ptr::<CoverageMap, default_delete<CoverageMap>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DataChannel, default_delete<DataChannel>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DataChannel, default_delete<DataChannel>>) {
        unique_ptr::<DataChannel, default_delete<DataChannel>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Environment, default_delete<Environment>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Environment, default_delete<Environment>>) {
        unique_ptr::<Environment, default_delete<Environment>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ExploreMutator, default_delete<ExploreMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExploreMutator, default_delete<ExploreMutator>>) {
        unique_ptr::<ExploreMutator, default_delete<ExploreMutator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<FeatureWeights, default_delete<FeatureWeights>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FeatureWeights, default_delete<FeatureWeights>>) {
        unique_ptr::<FeatureWeights, default_delete<FeatureWeights>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Generator, default_delete<Generator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Generator, default_delete<Generator>>) {
        unique_ptr::<Generator, default_delete<Generator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<GeneratorSet, default_delete<GeneratorSet>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GeneratorSet, default_delete<GeneratorSet>>) {
        unique_ptr::<GeneratorSet, default_delete<GeneratorSet>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Minimizer, default_delete<Minimizer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Minimizer, default_delete<Minimizer>>) {
        unique_ptr::<Minimizer, default_delete<Minimizer>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Mutator, default_delete<Mutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Mutator, default_delete<Mutator>>) {
        unique_ptr::<Mutator, default_delete<Mutator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MutatorSet, default_delete<MutatorSet>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MutatorSet, default_delete<MutatorSet>>) {
        unique_ptr::<MutatorSet, default_delete<MutatorSet>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ProbingMutator, default_delete<ProbingMutator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ProbingMutator, default_delete<ProbingMutator>>) {
        unique_ptr::<ProbingMutator, default_delete<ProbingMutator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Program, default_delete<Program>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Program, default_delete<Program>>) {
        unique_ptr::<Program, default_delete<Program>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Reducer, default_delete<Reducer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Reducer, default_delete<Reducer>>) {
        unique_ptr::<Reducer, default_delete<Reducer>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ReprlChild, default_delete<ReprlChild>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ReprlChild, default_delete<ReprlChild>>) {
        unique_ptr::<ReprlChild, default_delete<ReprlChild>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ScriptRunner, default_delete<ScriptRunner>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ScriptRunner, default_delete<ScriptRunner>>) {
        unique_ptr::<ScriptRunner, default_delete<ScriptRunner>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrProgram {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrProgram) {
        UniquePtrProgram::destroy::<*const Program, (), (), *const Program>(&*this)
    }
}

impl rt::Destroy for UniquePtrGeneratorSelector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrGeneratorSelector) {
        UniquePtrGeneratorSelector::destroy::<*mut Generator, (), (), *mut Generator>(&*this)
    }
}

impl rt::Destroy for UniquePtrMutatorSelector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMutatorSelector) {
        UniquePtrMutatorSelector::destroy::<*mut Mutator, (), (), *mut Mutator>(&*this)
    }
}

impl rt::Destroy for unique_ptr<SyntaxChecker, default_delete<SyntaxChecker>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SyntaxChecker, default_delete<SyntaxChecker>>) {
        unique_ptr::<SyntaxChecker, default_delete<SyntaxChecker>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrGeneratorWeightedSelector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrGeneratorWeightedSelector) {
        UniquePtrGeneratorWeightedSelector::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrMutatorWeightedSelector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMutatorWeightedSelector) {
        UniquePtrMutatorWeightedSelector::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Worker, default_delete<Worker>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Worker, default_delete<Worker>>) {
        unique_ptr::<Worker, default_delete<Worker>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrBinding {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBinding) { UniquePtrBinding::destroy(&*this) }
}

impl rt::Destroy for UniquePtrScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrScope) { UniquePtrScope::destroy(&*this) }
}

impl rt::Destroy for unique_ptr<ScopeAnalysis, default_delete<ScopeAnalysis>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ScopeAnalysis, default_delete<ScopeAnalysis>>) {
        unique_ptr::<ScopeAnalysis, default_delete<ScopeAnalysis>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Tree, default_delete<Tree>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Tree, default_delete<Tree>>) {
        unique_ptr::<Tree, default_delete<Tree>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrIdentifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIdentifier) { UniquePtrIdentifier::destroy(&*this) }
}

rt::leads!(UniquePtrIdentifier => __hash_node<Ptr<Identifier>, Ptr<Identifier>>, |this| this.arrow());

impl rt::Destroy for UniquePtrStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStatement) { UniquePtrStatement::destroy(&*this) }
}

rt::leads!(UniquePtrStatement => __hash_node<Ptr<Statement>, Ptr<Statement>>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeAction, __hash_node_destructor<allocator<HashNodeAction>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeAction, __hash_node_destructor<allocator<HashNodeAction>>>) {
        <unique_ptr_2<HashNodeAction, __hash_node_destructor<allocator<HashNodeAction>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeAction, __hash_node_destructor<allocator<HashNodeAction>>> => HashNodeAction, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>>,
    ) {
        <unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>> => HashNodeBindingInfo, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeI32U32, __hash_node_destructor<allocator<HashNodeI32U32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeI32U32, __hash_node_destructor<allocator<HashNodeI32U32>>>) {
        <unique_ptr_2<HashNodeI32U32, __hash_node_destructor<allocator<HashNodeI32U32>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeI32U32, __hash_node_destructor<allocator<HashNodeI32U32>>> => HashNodeI32U32, |this| this.arrow());

impl rt::Destroy for UniquePtrU32HashValueTypeUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32HashValueTypeUsize) { UniquePtrU32HashValueTypeUsize::destroy_3(&*this) }
}

rt::leads!(UniquePtrU32HashValueTypeUsize => __hash_node<HashValueTypeUsizeU32, PairU32ConstUsize>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeStatement, __hash_node_destructor<allocator<HashNodeStatement>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeStatement, __hash_node_destructor<allocator<HashNodeStatement>>>,
    ) {
        <unique_ptr_2<HashNodeStatement, __hash_node_destructor<allocator<HashNodeStatement>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeStatement, __hash_node_destructor<allocator<HashNodeStatement>>> => HashNodeStatement, |this| this.arrow());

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
        <unique_ptr_2<TreeNodeSelectorRegistryEntry, __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeSelectorRegistryEntry, __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry>>> => TreeNodeSelectorRegistryEntry, |this| this.arrow());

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
        >>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeSelectorRegistryEntry_2, __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_2>>> => TreeNodeSelectorRegistryEntry_2, |this| this.arrow());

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
        >>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeSelectorRegistryEntry_3, __tree_node_destructor<allocator<TreeNodeSelectorRegistryEntry_3>>> => TreeNodeSelectorRegistryEntry_3, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeStringMapUsize, __tree_node_destructor<allocator<TreeNodeStringMapUsize>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeStringMapUsize, __tree_node_destructor<allocator<TreeNodeStringMapUsize>>>,
    ) {
        <unique_ptr_2<TreeNodeStringMapUsize, __tree_node_destructor<allocator<TreeNodeStringMapUsize>>>>::destroy(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeStringMapUsize, __tree_node_destructor<allocator<TreeNodeStringMapUsize>>> => TreeNodeStringMapUsize, |this| this.arrow());

impl rt::Destroy for UniquePtrStringValueTypeHit {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeHit) { UniquePtrStringValueTypeHit::destroy(&*this) }
}

rt::leads!(UniquePtrStringValueTypeHit => __tree_node<ValueTypeHit, PairStringBasicStringHit>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeI32StringView, __tree_node_destructor<allocator<TreeNodeI32StringView>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeI32StringView, __tree_node_destructor<allocator<TreeNodeI32StringView>>>,
    ) {
        <unique_ptr_2<TreeNodeI32StringView, __tree_node_destructor<allocator<TreeNodeI32StringView>>>>::destroy_3(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeI32StringView, __tree_node_destructor<allocator<TreeNodeI32StringView>>> => TreeNodeI32StringView, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeSignatureInfo, __tree_node_destructor<allocator<TreeNodeSignatureInfo>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeSignatureInfo, __tree_node_destructor<allocator<TreeNodeSignatureInfo>>>,
    ) {
        <unique_ptr_2<TreeNodeSignatureInfo, __tree_node_destructor<allocator<TreeNodeSignatureInfo>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeSignatureInfo, __tree_node_destructor<allocator<TreeNodeSignatureInfo>>> => TreeNodeSignatureInfo, |this| this.arrow());

impl rt::Destroy for UniquePtrUsizeValueTypeUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeValueTypeUsize) { UniquePtrUsizeValueTypeUsize::destroy(&*this) }
}

rt::leads!(UniquePtrUsizeValueTypeUsize => __tree_node<ValueTypeUsize, PairUsizeConstUsize>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<pair<BuilderSlot, Ptr<Statement>>, Ptr<__destruct_n>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<pair<BuilderSlot, Ptr<Statement>>, Ptr<__destruct_n>>) {
        <unique_ptr_2<pair<BuilderSlot, Ptr<Statement>>, Ptr<__destruct_n>>>::destroy_2(&*this)
    }
}

impl rt::Destroy for UniquePtrBuilderSlot {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBuilderSlot) { UniquePtrBuilderSlot::destroy(&*this) }
}

impl rt::Destroy for unique_ptr<TupleThreadStructRunClosure, default_delete<TupleThreadStructRunClosure>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TupleThreadStructRunClosure, default_delete<TupleThreadStructRunClosure>>) {
        unique_ptr::<TupleThreadStructRunClosure, default_delete<TupleThreadStructRunClosure>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TupleThreadStructLaunchClosure, default_delete<TupleThreadStructLaunchClosure>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TupleThreadStructLaunchClosure, default_delete<TupleThreadStructLaunchClosure>>,
    ) {
        unique_ptr::<TupleThreadStructLaunchClosure, default_delete<TupleThreadStructLaunchClosure>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for UniquePtrArgSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArgSpec) { UniquePtrArgSpec::destroy(&*this) }
}

impl rt::Destroy for unique_ptr_2<u32, Ptr<__destruct_n>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<u32, Ptr<__destruct_n>>) {
        <unique_ptr_2<u32, Ptr<__destruct_n>>>::destroy_2(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<u32, __temporary_buffer_deleter<u32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<u32, __temporary_buffer_deleter<u32>>) {
        <unique_ptr_2<u32, __temporary_buffer_deleter<u32>>>::destroy(&*this)
    }
}

#[inline]
pub unsafe fn make_unique_call_mutator() -> unique_ptr<CallMutator, default_delete<CallMutator>> {
    let p = rt::operator_new(size_of::<CallMutator>()).cast::<CallMutator>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_combine_mutator() -> unique_ptr<CombineMutator, default_delete<CombineMutator>> {
    let p = rt::operator_new(size_of::<CombineMutator>()).cast::<CombineMutator>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_dataflow_reducer() -> unique_ptr<DataflowReducer, default_delete<DataflowReducer>> {
    let p = rt::operator_new(size_of::<DataflowReducer>()).cast::<DataflowReducer>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_duplicate_mutator() -> unique_ptr<DuplicateMutator, default_delete<DuplicateMutator>> {
    let p = rt::operator_new(size_of::<DuplicateMutator>()).cast::<DuplicateMutator>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_expression_mutator() -> unique_ptr<ExpressionMutator, default_delete<ExpressionMutator>> {
    let p = rt::operator_new(size_of::<ExpressionMutator>()).cast::<ExpressionMutator>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_expression_simplifier()
-> unique_ptr<ExpressionSimplifier, default_delete<ExpressionSimplifier>> {
    let p = rt::operator_new(size_of::<ExpressionSimplifier>()).cast::<ExpressionSimplifier>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_2_args_u32(
    __args: Ptr<i8>,
    __args_2: Ptr<Ptr<i8>>,
    __args_3: Ptr<f64>,
    __args_4: Ptr<u32>,
    __args_5: Ptr<
        Option<
            unsafe fn(*mut GenContext, *mut CodeGen, *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>) -> bool,
        >,
    >,
) -> unique_ptr<FnGenerator, default_delete<FnGenerator>> {
    let p = rt::operator_new(size_of::<FnGenerator>()).cast::<FnGenerator>();
    rt::scoped!(string, t = string::with_value(__args, rt::zeroed!(allocator<i8>)));
    p.construct(t.p(), string_view::from_value(*__args_2), *__args_3, *__args_4, *__args_5);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_input_mutator() -> unique_ptr<InputMutator, default_delete<InputMutator>> {
    let p = rt::operator_new(size_of::<InputMutator>()).cast::<InputMutator>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_2_args_string(
    __args: Ptr<[i8; 10]>,
    __args_2: Ptr<[i8; 62]>,
    __args_3: Ptr<i32>,
    __args_4: Ptr<vector<string, allocator<string>>>,
    __args_5: Ptr<bool>,
) -> unique_ptr<InsertMutator, default_delete<InsertMutator>> {
    let p = rt::operator_new(size_of::<InsertMutator>()).cast::<InsertMutator>();
    rt::scoped!(string, t = string::with_value(__args.cast(), rt::zeroed!(allocator<i8>)));
    rt::temp!(t_2, vector<string, allocator<string>>);
    p.construct(
        t.p(),
        string_view::from_value(__args_2.cast()),
        *__args_3 as f64,
        {
            *t_2.p().m() = vector::new_move(__args_4);
            t_2.live()
        },
        *__args_5,
        1,
        2,
        false,
        1,
        false,
    );
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_2_args_bool(
    __args: Ptr<[i8; 7]>,
    __args_2: Ptr<[i8; 65]>,
    __args_3: Ptr<i32>,
    __args_4: Ptr<vector<string, allocator<string>>>,
    __args_5: Ptr<bool>,
    __args_6: Ptr<i32>,
    __args_7: Ptr<i32>,
    __args_8: Ptr<bool>,
    __args_9: Ptr<i32>,
    __args_10: Ptr<bool>,
) -> unique_ptr<InsertMutator, default_delete<InsertMutator>> {
    let p = rt::operator_new(size_of::<InsertMutator>()).cast::<InsertMutator>();
    rt::scoped!(string, t = string::with_value(__args.cast(), rt::zeroed!(allocator<i8>)));
    rt::temp!(t_2, vector<string, allocator<string>>);
    p.construct(
        t.p(),
        string_view::from_value(__args_2.cast()),
        *__args_3 as f64,
        {
            *t_2.p().m() = vector::new_move(__args_4);
            t_2.live()
        },
        *__args_5,
        *__args_6,
        *__args_7,
        *__args_8,
        *__args_9,
        *__args_10,
    );
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_2_args_0(
    __args: Ptr<[i8; 8]>,
    __args_2: Ptr<[i8; 37]>,
    __args_3: Ptr<i32>,
    __args_4: Ptr<vector<string, allocator<string>>>,
    __args_5: Ptr<bool>,
    __args_6: Ptr<i32>,
    __args_7: Ptr<i32>,
    __args_8: Ptr<bool>,
    __args_9: Ptr<i32>,
) -> unique_ptr<InsertMutator, default_delete<InsertMutator>> {
    let p = rt::operator_new(size_of::<InsertMutator>()).cast::<InsertMutator>();
    rt::scoped!(string, t = string::with_value(__args.cast(), rt::zeroed!(allocator<i8>)));
    rt::temp!(t_2, vector<string, allocator<string>>);
    p.construct(
        t.p(),
        string_view::from_value(__args_2.cast()),
        *__args_3 as f64,
        {
            *t_2.p().m() = vector::new_move(__args_4);
            t_2.live()
        },
        *__args_5,
        *__args_6,
        *__args_7,
        *__args_8,
        *__args_9,
        false,
    );
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_list_trimmer() -> unique_ptr<ListTrimmer, default_delete<ListTrimmer>> {
    let p = rt::operator_new(size_of::<ListTrimmer>()).cast::<ListTrimmer>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_operation_mutator() -> unique_ptr<OperationMutator, default_delete<OperationMutator>> {
    let p = rt::operator_new(size_of::<OperationMutator>()).cast::<OperationMutator>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_remove_mutator() -> unique_ptr<RemoveMutator, default_delete<RemoveMutator>> {
    let p = rt::operator_new(size_of::<RemoveMutator>()).cast::<RemoveMutator>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_reorder_mutator() -> unique_ptr<ReorderMutator, default_delete<ReorderMutator>> {
    let p = rt::operator_new(size_of::<ReorderMutator>()).cast::<ReorderMutator>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_splice_mutator() -> unique_ptr<SpliceMutator, default_delete<SpliceMutator>> {
    let p = rt::operator_new(size_of::<SpliceMutator>()).cast::<SpliceMutator>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_statement_remover() -> unique_ptr<StatementRemover, default_delete<StatementRemover>> {
    let p = rt::operator_new(size_of::<StatementRemover>()).cast::<StatementRemover>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_truncator() -> unique_ptr<Truncator, default_delete<Truncator>> {
    let p = rt::operator_new(size_of::<Truncator>()).cast::<Truncator>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_unwrapper() -> unique_ptr<Unwrapper, default_delete<Unwrapper>> {
    let p = rt::operator_new(size_of::<Unwrapper>()).cast::<Unwrapper>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_wrap_mutator() -> unique_ptr<WrapMutator, default_delete<WrapMutator>> {
    let p = rt::operator_new(size_of::<WrapMutator>()).cast::<WrapMutator>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_2_args(
    __args: Ptr<UniquePtrProgram>,
    __args_2: Ptr<UniquePtrProgram>,
) -> unique_ptr<Corpus, default_delete<Corpus>> {
    let p = rt::operator_new(size_of::<Corpus>()).cast::<Corpus>();
    p.construct(UniquePtrProgram::new_move(__args), UniquePtrProgram::new_move(__args_2));
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_explore_mutator() -> unique_ptr<ExploreMutator, default_delete<ExploreMutator>> {
    let p = rt::operator_new(size_of::<ExploreMutator>()).cast::<ExploreMutator>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_feature_weights() -> unique_ptr<FeatureWeights, default_delete<FeatureWeights>> {
    let p = rt::operator_new(size_of::<FeatureWeights>()).cast::<FeatureWeights>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_minimizer(options: MinimizerOptions) -> unique_ptr<Minimizer, default_delete<Minimizer>> {
    let p = rt::operator_new(size_of::<Minimizer>()).cast::<Minimizer>();
    p.construct(options);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_probing_mutator() -> unique_ptr<ProbingMutator, default_delete<ProbingMutator>> {
    let p = rt::operator_new(size_of::<ProbingMutator>()).cast::<ProbingMutator>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_syntax_checker() -> unique_ptr<SyntaxChecker, default_delete<SyntaxChecker>> {
    let p = rt::operator_new(size_of::<SyntaxChecker>()).cast::<SyntaxChecker>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_worker(fuzzer: Ptr<Fuzzer>, id: i32) -> unique_ptr<Worker, default_delete<Worker>> {
    let p = rt::operator_new(size_of::<Worker>()).cast::<Worker>();
    p.construct(fuzzer, id);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_scope_analysis() -> unique_ptr<ScopeAnalysis, default_delete<ScopeAnalysis>> {
    let p = rt::operator_new(size_of::<ScopeAnalysis>()).cast::<ScopeAnalysis>();
    p.construct();
    unique_ptr::with_ptr(p)
}
