// Copyright 2018 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/container/internal/raw_hash_map.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::lib::absl::functional::function_ref;
use crate::lib::absl::functional::function_ref::FunctionRef_4;
use crate::lib::functional::equal_to;
use crate::lib::memory::{ConstructAt, Construct_2, allocator, allocator_traits};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{ForwardAsTuple, forward_as_tuple_10, forward_as_tuple_2, tuple, tuple_5};
use crate::lib::utility::{PIECEWISE_CONSTRUCT_STATIC, pair, piecewise_construct_t};
use crate::lib::vector::vector;
use crate::src::base::hashing::hash;
use crate::src::common::globals::WasmCodePointer;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    Call, Call_2, EqualElement, HashElement, HashKey, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    CommonFields, CreateDefault, DtorPolicy, EmplaceAt, FindOrPrepareInsert, FindOrPrepareInsertSmall, GetDtorPolicy,
    P, R, RawHashSetIteratorZoneAllocator, ToSlot, Value_2, raw_hash_set, raw_hash_set_3, raw_hash_set_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Node;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::Scope;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetStringView;
#[cfg(feature = "unittests")]
use crate::lib::memory::UniquePtrMoveOnlyAny;
#[cfg(feature = "unittests")]
use crate::lib::utility::PairRawHashSetIterator_5;
#[cfg(feature = "unittests")]
use crate::lib::vector::VectorASTNodePtrAllocator;
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyMoveOnlyAny;
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::RawHashSetIteratorRegexp;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::DFAState;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "v8")]
use crate::imports::throw_std_out_of_range;
#[cfg(feature = "v8")]
use crate::include::cppgc::trace_trait::TraceDescriptor;
#[cfg(feature = "v8")]
use crate::lib::functional::EqualToOpIndex;
#[cfg(feature = "v8")]
use crate::lib::memory::UniquePtrTypedSlots;
#[cfg(feature = "v8")]
use crate::lib::utility::{
    PairBasicBlockPtr, PairBlockIndex, PairDeoptFramePtr, PairI32ConstOpIndex, PairNodeBasePtr, PairOpIndexConstBool,
    PairOpIndexConstMapMaskAndOr, PairOpIndexConstOpIndex, PairOpIndexConstValueType, PairOpIndexPairConst, PairPhiPtr,
    PairStringVConst,
};
#[cfg(feature = "v8")]
use crate::lib::vector::{VectorPooledPage, VectorPooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position::SourcePosition;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::Instruction;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex, V};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{BaseData, MemoryAddress};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::AllocateOp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{SnapshotTableKeyKeyDataOpIndex, SnapshotTableKeyObjectField};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducerDeduplicator;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::cpp_snapshot::WrapperInfo;
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::{HashMutablePage, MutablePage};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::GapMoveTargetsRegister;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabellerNodeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{DeoptFrame, InlinedAllocation, LoadTaggedField, NodeBase, Phi, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc::RegallocLoopInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
#[cfg(feature = "v8")]
use crate::src::objects::string::String;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::turboshaft_graph_interface::BlockPhis;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{
    ZoneAllocator, ZoneAllocatorAllocateOpAllocateOp, ZoneAllocatorAllocateOpU32, ZoneAllocatorAstRawStringPtrPairI32,
    ZoneAllocatorBasicBlockBasicBlock, ZoneAllocatorBasicBlockBasicBlock_2, ZoneAllocatorBasicBlockPhi,
    ZoneAllocatorBlockPtrPairBlockPhis, ZoneAllocatorInlinedAllocationPtrPairBasicBlock,
    ZoneAllocatorInlinedAllocationPtrPairCandidateStatus, ZoneAllocatorInstruction, ZoneAllocatorLoadTaggedField,
    ZoneAllocatorMemoryAddress, ZoneAllocatorObjectField, ZoneAllocatorOpIndexPairBaseData,
    ZoneAllocatorOpIndexPairBlockIndex, ZoneAllocatorOpIndexPairStringEscapeAnalysisReducerDeduplicator,
    ZoneAllocatorPhi, ZoneAllocatorU32PairU32, ZoneAllocatorValueNodePtrPairBasicBlock,
    ZoneAllocatorValueNodePtrPairIsize, ZoneAllocatorValueNodePtrPairValueNode,
};
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneVectorPhi;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicyBool, FlatHashMapPolicyElidedStringPart, FlatHashMapPolicyMapMaskAndOr,
    FlatHashMapPolicyMaybeSnapshot, FlatHashMapPolicyOpIndexSnapshotTableKeyDoublyThreadedList,
    FlatHashMapPolicyOpIndexZoneVector, FlatHashMapPolicyRegister, FlatHashMapPolicySnapshotTableSnapshotNodeBase,
    FlatHashMapPolicyStoreObservability, FlatHashMapPolicyValueNode, FlatHashMapPolicyValueType,
    FlatHashMapPolicyVariable,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorHeapObjectHeaderPtrFlatHashMapPolicyHeapEntry, RawHashSetZoneAllocator,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::hash::internal::hash::HashOpIndex;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawHashMapFlatHashMapPolicy<Policy> {
    pub base: raw_hash_set<Policy>,
    pub _of: std::marker::PhantomData<Policy>,
}

impl<T: Copy, U: Copy> RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<T, U>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new_move<const N: bool, V: Copy, W: Copy>(p1: *mut Self) -> Self {
        Self {
            base: raw_hash_set::<FlatHashMapPolicy<T, U>>::new_move::<N, map_slot_type<T, U>, V, W, false>(
                p1 as *mut raw_hash_set<FlatHashMapPolicy<T, U>>,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy<const N: u32>(this: *mut Self)
    where
        DtorPolicy: R<N, 8>,
    {
        raw_hash_set::<FlatHashMapPolicy<T, U>>::destroy::<N>(this as *mut raw_hash_set<FlatHashMapPolicy<T, U>>);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        raw_hash_set::<FlatHashMapPolicy<T, U>>::destroy_2::<8, 4>(this as *mut raw_hash_set<FlatHashMapPolicy<T, U>>);
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        raw_hash_set<FlatHashMapPolicy<T, U>>: P,
    {
        raw_hash_set::<FlatHashMapPolicy<T, U>>::destroy_3(this as *mut raw_hash_set<FlatHashMapPolicy<T, U>>);
    }

    #[inline]
    pub unsafe fn new<const N: bool>() -> Self
    where
        CommonFields: CreateDefault<N>,
    {
        Self { base: raw_hash_set::<FlatHashMapPolicy<T, U>>::new::<N>(), _of: std::marker::PhantomData }
    }

    /// All `try_emplace()` overloads make the same guarantees regarding rvalue
    /// arguments as `std::unordered_map::try_emplace()`, namely that these
    /// functions will not move from rvalue arguments if insertions do not happen.
    #[inline]
    pub unsafe fn try_emplace<K: Copy>(
        this: *mut Self,
        k: *mut K,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<T, U>, map_slot_type<T, U>>, bool>
    where
        Self: TryEmplaceImpl<K, T, U>,
    {
        <Self as TryEmplaceImpl<K, T, U>>::try_emplace_impl(this, k)
    }

    #[inline]
    pub unsafe fn index<K: Copy>(this: *mut Self, key: *mut K) -> *mut U
    where
        Self: TryEmplaceImpl<K, T, U>,
    {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<T, U>(raw_hash_set::<FlatHashMapPolicy<T, U>>::unchecked_deref(
            Self::try_emplace::<K>(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn try_emplace_impl(
        this: *mut Self,
        k: *const T,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<T, U>, map_slot_type<T, U>>, bool>
    where
        raw_hash_set<FlatHashMapPolicy<T, U>>:
            FindOrPrepareInsert<T, map_slot_type<T, U>, (), ()> + EmplaceAt<T, U, *const T, tuple_5, tuple<*const T>>,
    {
        let res = <raw_hash_set<FlatHashMapPolicy<T, U>> as FindOrPrepareInsert<T, map_slot_type<T, U>, (), ()>>::find_or_prepare_insert(this as *mut raw_hash_set<FlatHashMapPolicy<T, U>>, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            <raw_hash_set<FlatHashMapPolicy<T, U>> as EmplaceAt<T, U, *const T, tuple_5, tuple<*const T>>>::emplace_at(
                this as *mut raw_hash_set<FlatHashMapPolicy<T, U>>,
                res.first,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_10::<*const T>(k),
                &mut forward_as_tuple_2(),
            );
        }
        pair::with_u1(
            raw_hash_set::<FlatHashMapPolicy<T, U>>::non_iterable_iterator_at_slot::<map_slot_type<T, U>>(
                this as *mut raw_hash_set<FlatHashMapPolicy<T, U>>,
                res.first,
            ),
            res.second,
        )
    }
}

pub trait NewMove<const N: bool, T, U>: Sized {
    unsafe fn new_move(p1: *mut Self) -> Self;
}

pub trait Destroy<const N: u32>: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[cfg(feature = "v8")]
pub type RawHashMapTraceDescriptor =
    RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>>;

#[cfg(feature = "v8")]
pub type RawHashMapWrapperInfo = RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<*const HeapObjectHeader, WrapperInfo>>;

#[cfg(feature = "v8")]
pub type RawHashMapHeapEntryHeapObjectHeader =
    RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>;

#[cfg(feature = "redline")]
pub type RawHashMapNode = RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<*const Node, *mut Node>>;

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_map<Policy, Params0, Params1, Params2> {
    pub base: RawHashSetZoneAllocator<Policy, Params0, Params1, Params2>,
    pub _of: std::marker::PhantomData<(Policy, Params0, Params1, Params2)>,
}

#[cfg(feature = "v8")]
pub type RawHashMapAstRawString = raw_hash_map<
    FlatHashMapPolicy<*const AstRawString, i32>,
    HashEqHash<*const AstRawString>,
    HashEqEq<*const AstRawString>,
    ZoneAllocatorAstRawStringPtrPairI32,
>;

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, Params0: Copy, Params1: Copy>
    raw_hash_map<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>
{
    #[inline]
    pub unsafe fn construct<const N: bool>(
        this: *mut Self,
        p1: usize,
        p2: Params0,
        p3: Params1,
        p4: ZoneAllocator<pair<T, U>>,
    ) where
        CommonFields: CreateDefault<N>,
        FlatHashMapPolicy<T, U>: Value_2<Params0, Params1, ZoneAllocator<pair<T, U>>>,
    {
        RawHashSetZoneAllocator::<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>::construct_with_reservation_size::<N, map_slot_type<T, U>>(this as *mut RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>: P,
    {
        RawHashSetZoneAllocator::<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>::destroy_2(
            this as *mut RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>,
        );
    }

    #[inline]
    pub unsafe fn try_emplace<V: Copy, K: Copy>(
        this: *mut Self,
        k: *mut V,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<T, U>,
            Params0,
            Params1,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
        bool,
    >
    where
        RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>:
            FindOrPrepareInsertSmall<V, map_slot_type<T, U>, ()> + ToSlot<map_slot_type<T, U>>,
        HashElement<Params0, true, 0>: Call<V, V>,
        FlatHashMapPolicy<T, U>: Value_2<Params0, Params1, ZoneAllocator<pair<T, U>>>,
        allocator_traits<ZoneAllocator<pair<T, U>>>: Construct_2<
                *mut ZoneAllocator<pair<T, U>>,
                pair<T, U>,
                piecewise_construct_t,
                tuple<*mut V>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<*mut V>,
                tuple_5,
            > + Construct_2<
                *mut ZoneAllocator<pair<T, U>>,
                pair<T, U>,
                piecewise_construct_t,
                tuple<*mut V>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<*mut V>,
                tuple_5,
            >,
        *mut V: ForwardAsTuple<K>,
        FunctionRef_4: function_ref::New<*mut HashKey<Params0, V, true, 0>, HashKey<Params0, V, true, 0>>,
        EqualElement<V, Params1>: Call_2<T, *const T, U, bool, T, *const T, *mut U>,
    {
        Self::try_emplace_impl::<V, K>(this, k)
    }

    #[inline]
    pub unsafe fn at<K: Copy>(this: *mut Self, key: *const K) -> *mut U
    where
        EqualElement<K, Params1>: Call_2<T, *const T, U, bool, T, *const T, *mut U>,
        RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>:
            ToSlot<map_slot_type<T, U>>,
        HashElement<Params0, true, 0>: Call<K, K>,
    {
        let it = RawHashSetZoneAllocator::<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>::find::<
            K,
            map_slot_type<T, U>,
            FlatHashMapPolicyBase,
        >(
            this as *mut RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>,
            key,
        );
        if RawHashSetZoneAllocator::<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>::unchecked_equals(it, RawHashSetZoneAllocator::<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>::end::<map_slot_type<T, U>>(this as *mut RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>)) {
            throw_std_out_of_range(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<T, U>(RawHashSetZoneAllocator::<
            FlatHashMapPolicy<T, U>,
            Params0,
            Params1,
            ZoneAllocator<pair<T, U>>,
        >::unchecked_deref(it))
    }

    #[inline]
    pub unsafe fn try_emplace_impl<V: Copy, K: Copy>(
        this: *mut Self,
        k: *mut V,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<T, U>,
            Params0,
            Params1,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
        bool,
    >
    where
        RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>:
            FindOrPrepareInsertSmall<V, map_slot_type<T, U>, ()> + ToSlot<map_slot_type<T, U>>,
        HashElement<Params0, true, 0>: Call<V, V>,
        FlatHashMapPolicy<T, U>: Value_2<Params0, Params1, ZoneAllocator<pair<T, U>>>,
        allocator_traits<ZoneAllocator<pair<T, U>>>: Construct_2<
                *mut ZoneAllocator<pair<T, U>>,
                pair<T, U>,
                piecewise_construct_t,
                tuple<*mut V>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<*mut V>,
                tuple_5,
            > + Construct_2<
                *mut ZoneAllocator<pair<T, U>>,
                pair<T, U>,
                piecewise_construct_t,
                tuple<*mut V>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<*mut V>,
                tuple_5,
            >,
        *mut V: ForwardAsTuple<K>,
        FunctionRef_4: function_ref::New<*mut HashKey<Params0, V, true, 0>, HashKey<Params0, V, true, 0>>,
        EqualElement<V, Params1>: Call_2<T, *const T, U, bool, T, *const T, *mut U>,
    {
        let res = RawHashSetZoneAllocator::<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>::find_or_prepare_insert::<V, map_slot_type<T, U>, (), FlatHashMapPolicyBase>(this as *mut RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            RawHashSetZoneAllocator::<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>::emplace_at_piecewise_construct_t::<*mut V>(this as *mut RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>, res.first, PIECEWISE_CONSTRUCT_STATIC.p(), &mut <*mut V as ForwardAsTuple<K>>::forward_as_tuple(k), &mut forward_as_tuple_2());
        }
        pair::with_u1(RawHashSetZoneAllocator::<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>::non_iterable_iterator_at_slot::<map_slot_type<T, U>>(this as *mut RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>, res.first), res.second)
    }

    #[inline]
    pub unsafe fn try_emplace_impl_2(
        this: *mut Self,
        k: *const T,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<T, U>,
            Params0,
            Params1,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
        bool,
    >
    where
        RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>:
            FindOrPrepareInsertSmall<T, map_slot_type<T, U>, ()> + ToSlot<map_slot_type<T, U>>,
        HashElement<Params0, true, 0>: Call<T, T>,
        FlatHashMapPolicy<T, U>: Value_2<Params0, Params1, ZoneAllocator<pair<T, U>>>,
        allocator_traits<ZoneAllocator<pair<T, U>>>: Construct_2<
                *mut ZoneAllocator<pair<T, U>>,
                pair<T, U>,
                piecewise_construct_t,
                tuple<*const T>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<*const T>,
                tuple_5,
            > + Construct_2<
                *mut ZoneAllocator<pair<T, U>>,
                pair<T, U>,
                piecewise_construct_t,
                tuple<*const T>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<*const T>,
                tuple_5,
            >,
        FunctionRef_4: function_ref::New<*mut HashKey<Params0, T, true, 0>, HashKey<Params0, T, true, 0>>,
        EqualElement<T, Params1>: Call_2<T, *const T, U, bool, T, *const T, *mut U>,
    {
        let res = RawHashSetZoneAllocator::<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>::find_or_prepare_insert::<T, map_slot_type<T, U>, (), FlatHashMapPolicyBase>(this as *mut RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            RawHashSetZoneAllocator::<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>::emplace_at_piecewise_construct_t::<*const T>(this as *mut RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>, res.first, PIECEWISE_CONSTRUCT_STATIC.p(), &mut forward_as_tuple_10::<*const T>(k), &mut forward_as_tuple_2());
        }
        pair::with_u1(RawHashSetZoneAllocator::<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>::non_iterable_iterator_at_slot::<map_slot_type<T, U>>(this as *mut RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>, res.first), res.second)
    }
}

#[cfg(feature = "v8")]
pub type RawHashMapInstruction = raw_hash_map<
    FlatHashMapPolicy<*const Instruction, SourcePosition>,
    HashEqHash<*const Instruction>,
    HashEqEq<*const Instruction>,
    ZoneAllocatorInstruction,
>;

#[cfg(feature = "v8")]
pub type RawHashMapAllocateOpAllocateOp = raw_hash_map<
    FlatHashMapPolicy<*const AllocateOp, *const AllocateOp>,
    HashEqHash<*const AllocateOp>,
    HashEqEq<*const AllocateOp>,
    ZoneAllocatorAllocateOpAllocateOp,
>;

#[cfg(feature = "v8")]
pub type RawHashMapAllocateOpU32 = raw_hash_map<
    FlatHashMapPolicy<*const AllocateOp, u32>,
    HashEqHash<*const AllocateOp>,
    HashEqEq<*const AllocateOp>,
    ZoneAllocatorAllocateOpU32,
>;

#[cfg(feature = "v8")]
pub type RawHashMapBasicBlockBasicBlock = raw_hash_map<
    FlatHashMapPolicy<*const BasicBlock, *const BasicBlock>,
    HashEqHash<*const BasicBlock>,
    HashEqEq<*const BasicBlock>,
    ZoneAllocatorBasicBlockBasicBlock,
>;

#[cfg(feature = "v8")]
pub type RawHashMapNodeInfo =
    RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<*const NodeBase, MaglevGraphLabellerNodeInfo>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_map_2<Policy, Params0> {
    pub base: raw_hash_set_3<Policy, Params0>,
    pub _of: std::marker::PhantomData<(Policy, Params0)>,
}

#[cfg(feature = "v8")]
pub type RawHashMapBasePage = raw_hash_map_2<FlatHashMapPolicy<*mut BasePage, isize>, hash<*mut BasePage>>;

impl<T: Copy, U: Copy, Params0: Copy> raw_hash_map_2<FlatHashMapPolicy<*mut T, U>, Params0> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        raw_hash_set_3<FlatHashMapPolicy<*mut T, U>, Params0>: GetDtorPolicy,
    {
        raw_hash_set_3::<FlatHashMapPolicy<*mut T, U>, Params0>::destroy_2(
            this as *mut raw_hash_set_3<FlatHashMapPolicy<*mut T, U>, Params0>,
        );
    }
}

pub type RawHashMapI32I32 = RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<i32, i32>>;

#[cfg(feature = "unittests")]
pub type RawHashMapASTNode = RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<i32, VectorASTNodePtrAllocator>>;

#[cfg(feature = "v8")]
pub type RawHashMapI32PairZoneAllocator = raw_hash_map<
    FlatHashMapPolicyOpIndexSnapshotTableKeyDoublyThreadedList,
    Hash<i32>,
    equal_to<i32>,
    ZoneAllocator<PairI32ConstOpIndex>,
>;

#[cfg(feature = "v8")]
pub type RawHashMapHeapEntryI32 = RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<i32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type RawHashMapGapMoveTargets = RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<i32, GapMoveTargetsRegister>>;

#[cfg(feature = "unittests")]
pub type RawHashMapI32DFAState = RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<*mut DFAState, i32>>;

#[cfg(feature = "unittests")]
pub type RawHashMapI32Regexp = RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<*mut Regexp, i32>>;

#[cfg(feature = "redline")]
pub type RawHashMapStringView = RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<*mut Scope, FlatHashSetStringView>>;

#[cfg(feature = "v8")]
pub type RawHashMapOpIndexPairPairZoneAllocator =
    raw_hash_map<FlatHashMapPolicyStoreObservability, HashOpIndex, EqualToOpIndex, ZoneAllocator<PairOpIndexPairConst>>;

#[cfg(feature = "v8")]
pub type RawHashMapU32PairZoneAllocator =
    raw_hash_map<FlatHashMapPolicy<u32, u32>, Hash<u32>, equal_to<u32>, ZoneAllocatorU32PairU32>;

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> raw_hash_map<FlatHashMapPolicy<T, U>, Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>: P,
    {
        RawHashSetZoneAllocator::<FlatHashMapPolicy<T, U>, Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>::destroy(
            this as *mut RawHashSetZoneAllocator<
                FlatHashMapPolicy<T, U>,
                Hash<T>,
                equal_to<T>,
                ZoneAllocator<pair<T, U>>,
            >,
        );
    }
}

#[cfg(feature = "v8")]
pub type RawHashMapHeapEntryU32 = RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<u32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type RawHashMapRegallocLoopInfo = RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<u32, RegallocLoopInfo>>;

pub type RawHashMapI32Usize = RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<usize, i32>>;

#[cfg(feature = "unittests")]
pub type RawHashMapSnapshotSourceScopeData =
    RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<SnapshotScopeId, *mut SnapshotSourceScopeData>>;

#[cfg(feature = "v8")]
pub type RawHashMapPooledVirtualMemory =
    RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<*mut Isolate, VectorPooledVirtualMemory>>;

#[cfg(feature = "v8")]
impl<T: Copy> RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self
    where
        raw_hash_set<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>: P,
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        raw_hash_set::<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>::assign_move(
            this as *mut raw_hash_set<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>,
            p1 as *mut raw_hash_set<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>,
        );
        this
    }
}

pub trait AssignMove: Sized {
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self;
}

#[cfg(feature = "v8")]
pub type RawHashMapPooledPage = RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<*mut Isolate, VectorPooledPage>>;

#[cfg(feature = "v8")]
pub type RawHashMapMutablePage =
    raw_hash_map_2<FlatHashMapPolicy<*mut MutablePage, UniquePtrTypedSlots>, HashMutablePage>;

pub type RawHashMapU32 = RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<WasmCodePointer, u32>>;

#[cfg(feature = "v8")]
pub type RawHashMapBlock = raw_hash_map<
    FlatHashMapPolicy<*mut Block, BlockPhis>,
    HashEqHash<*mut Block>,
    HashEqEq<*mut Block>,
    ZoneAllocatorBlockPtrPairBlockPhis,
>;

#[cfg(feature = "v8")]
pub type RawHashMapBlockIndex =
    raw_hash_map<FlatHashMapPolicyVariable, Hash<BlockIndex>, equal_to<BlockIndex>, ZoneAllocator<PairBlockIndex>>;

#[cfg(feature = "v8")]
pub type RawHashMapMemoryAddress = raw_hash_map<
    FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>,
    Hash<MemoryAddress>,
    equal_to<MemoryAddress>,
    ZoneAllocatorMemoryAddress,
>;

#[cfg(feature = "v8")]
pub type RawHashMapOpIndexPairZoneAllocatorOpIndex = raw_hash_map<
    FlatHashMapPolicyOpIndexZoneVector,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<PairOpIndexConstOpIndex>,
>;

#[cfg(feature = "v8")]
pub type RawHashMapOpIndexPairZoneAllocatorBaseData = raw_hash_map<
    FlatHashMapPolicy<OpIndex, BaseData>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexPairBaseData,
>;

#[cfg(feature = "v8")]
pub type RawHashMapOpIndexPairZoneAllocatorBlockIndex = raw_hash_map<
    FlatHashMapPolicy<OpIndex, BlockIndex>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexPairBlockIndex,
>;

#[cfg(feature = "v8")]
pub type RawHashMapOpIndexPairZoneAllocatorBool =
    raw_hash_map<FlatHashMapPolicyBool, Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<PairOpIndexConstBool>>;

#[cfg(feature = "v8")]
pub type RawHashMapOpIndexPairZoneAllocatorMapMaskAndOr = raw_hash_map<
    FlatHashMapPolicyMapMaskAndOr,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<PairOpIndexConstMapMaskAndOr>,
>;

#[cfg(feature = "v8")]
pub type RawHashMapOpIndexPairZoneAllocatorValueType = raw_hash_map<
    FlatHashMapPolicyValueType,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<PairOpIndexConstValueType>,
>;

#[cfg(feature = "v8")]
pub type RawHashMapOpIndexPairZoneAllocatorStringEscapeAnalysisReducerDeduplicator = raw_hash_map<
    FlatHashMapPolicy<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexPairStringEscapeAnalysisReducerDeduplicator,
>;

#[cfg(feature = "v8")]
pub type RawHashMapString = raw_hash_map<
    FlatHashMapPolicyElidedStringPart,
    Hash<V<String>>,
    equal_to<V<String>>,
    ZoneAllocator<PairStringVConst>,
>;

#[cfg(feature = "v8")]
pub type RawHashMapBasicBlockPhi = raw_hash_map<
    FlatHashMapPolicy<*mut BasicBlock, *mut ZoneVectorPhi>,
    HashEqHash<*mut BasicBlock>,
    HashEqEq<*mut BasicBlock>,
    ZoneAllocatorBasicBlockPhi,
>;

#[cfg(feature = "v8")]
pub type RawHashMapBasicBlockMaybeSnapshot = raw_hash_map<
    FlatHashMapPolicyMaybeSnapshot,
    HashEqHash<*mut BasicBlock>,
    HashEqEq<*mut BasicBlock>,
    ZoneAllocator<PairBasicBlockPtr>,
>;

#[cfg(feature = "v8")]
pub type RawHashMapBasicBlockBasicBlock_2 = raw_hash_map<
    FlatHashMapPolicy<*mut BasicBlock, *mut BasicBlock>,
    HashEqHash<*mut BasicBlock>,
    HashEqEq<*mut BasicBlock>,
    ZoneAllocatorBasicBlockBasicBlock_2,
>;

#[cfg(feature = "v8")]
pub type RawHashMapDeoptFrame = raw_hash_map<
    FlatHashMapPolicyRegister,
    HashEqHash<*mut DeoptFrame>,
    HashEqEq<*mut DeoptFrame>,
    ZoneAllocator<PairDeoptFramePtr>,
>;

#[cfg(feature = "v8")]
pub type RawHashMapInlinedAllocationBasicBlock = raw_hash_map<
    FlatHashMapPolicy<*mut InlinedAllocation, *mut BasicBlock>,
    HashEqHash<*mut InlinedAllocation>,
    HashEqEq<*mut InlinedAllocation>,
    ZoneAllocatorInlinedAllocationPtrPairBasicBlock,
>;

#[cfg(feature = "v8")]
pub type RawHashMapInlinedAllocationCandidateStatus = raw_hash_map<
    FlatHashMapPolicy<*mut InlinedAllocation, CandidateStatus>,
    HashEqHash<*mut InlinedAllocation>,
    HashEqEq<*mut InlinedAllocation>,
    ZoneAllocatorInlinedAllocationPtrPairCandidateStatus,
>;

#[cfg(feature = "v8")]
pub type RawHashMapLoadTaggedField = raw_hash_map<
    FlatHashMapPolicy<*mut LoadTaggedField, *mut ValueNode>,
    HashEqHash<*mut LoadTaggedField>,
    HashEqEq<*mut LoadTaggedField>,
    ZoneAllocatorLoadTaggedField,
>;

#[cfg(feature = "v8")]
pub type RawHashMapNodeBase = raw_hash_map<
    FlatHashMapPolicySnapshotTableSnapshotNodeBase,
    HashEqHash<*mut NodeBase>,
    HashEqEq<*mut NodeBase>,
    ZoneAllocator<PairNodeBasePtr>,
>;

#[cfg(feature = "v8")]
pub type RawHashMapObjectField = raw_hash_map<
    FlatHashMapPolicy<ObjectField, SnapshotTableKeyObjectField>,
    Hash<ObjectField>,
    equal_to<ObjectField>,
    ZoneAllocatorObjectField,
>;

#[cfg(feature = "v8")]
pub type RawHashMapPhiValueNode =
    raw_hash_map<FlatHashMapPolicyValueNode, HashEqHash<*mut Phi>, HashEqEq<*mut Phi>, ZoneAllocator<PairPhiPtr>>;

#[cfg(feature = "v8")]
pub type RawHashMapPhiPhi =
    raw_hash_map<FlatHashMapPolicy<*mut Phi, *mut Phi>, HashEqHash<*mut Phi>, HashEqEq<*mut Phi>, ZoneAllocatorPhi>;

#[cfg(feature = "v8")]
pub type RawHashMapValueNodeIsize = raw_hash_map<
    FlatHashMapPolicy<*mut ValueNode, isize>,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
    ZoneAllocatorValueNodePtrPairIsize,
>;

#[cfg(feature = "v8")]
pub type RawHashMapValueNodeBasicBlock = raw_hash_map<
    FlatHashMapPolicy<*mut ValueNode, *mut BasicBlock>,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
    ZoneAllocatorValueNodePtrPairBasicBlock,
>;

#[cfg(feature = "v8")]
pub type RawHashMapValueNodeValueNode = raw_hash_map<
    FlatHashMapPolicy<*mut ValueNode, *mut ValueNode>,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
    ZoneAllocatorValueNodePtrPairValueNode,
>;

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, const N: bool, V: Copy, W: Copy> NewMove<N, V, W>
    for RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<T, U>>
{
    #[inline(always)]
    unsafe fn new_move(p1: *mut Self) -> Self {
        RawHashMapFlatHashMapPolicy::<FlatHashMapPolicy<T, U>>::new_move::<N, V, W>(p1)
    }
}

impl<T: Copy, U: Copy, const N: u32> Destroy<N> for RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<T, U>>
where
    DtorPolicy: R<N, 8>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RawHashMapFlatHashMapPolicy::<FlatHashMapPolicy<T, U>>::destroy::<N>(this) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, Params0: Copy, Params1: Copy> Destroy<0>
    for raw_hash_map<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>
where
    RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>: P,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        raw_hash_map::<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>::destroy(this)
    }
}

#[cfg(feature = "v8")]
impl NewMove<false, (), ()> for RawHashMapBasePage {
    #[inline(always)]
    unsafe fn new_move(p1: *mut Self) -> Self { RawHashMapBasePage::new_move(p1) }
}

impl<T: Copy, U: Copy, Params0: Copy> Destroy<0> for raw_hash_map_2<FlatHashMapPolicy<*mut T, U>, Params0>
where
    raw_hash_set_3<FlatHashMapPolicy<*mut T, U>, Params0>: GetDtorPolicy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { raw_hash_map_2::<FlatHashMapPolicy<*mut T, U>, Params0>::destroy(this) }
}

#[cfg(feature = "v8")]
impl<T: Copy> AssignMove for RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>
where
    raw_hash_set<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>: P,
    T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        RawHashMapFlatHashMapPolicy::<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>::assign_move(this, p1)
    }
}

#[cfg(feature = "v8")]
impl Destroy<0> for crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map::destroy(
            this,
        )
    }
}

#[cfg(feature = "v8")]
impl AssignMove for RawHashMapOpIndexPairZoneAllocatorBlockIndex {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        RawHashMapOpIndexPairZoneAllocatorBlockIndex::assign_move(this, p1)
    }
}

#[cfg(feature = "v8")]
impl NewMove<false, (), ()> for RawHashMapOpIndexPairZoneAllocatorBlockIndex {
    #[inline(always)]
    unsafe fn new_move(p1: *mut Self) -> Self { RawHashMapOpIndexPairZoneAllocatorBlockIndex::new_move(p1) }
}

impl<Policy: Copy, Params0: Copy> raw_hash_map_2<Policy, Params0> {
    #[inline]
    pub unsafe fn new<const N: bool>() -> Self
    where
        CommonFields: CreateDefault<N>,
    {
        Self { base: raw_hash_set_3::<Policy, Params0>::new::<N>(), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> raw_hash_map<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>> {
    #[inline]
    pub unsafe fn insert_or_assign<V: Copy>(
        this: *mut Self,
        k: *mut V,
        v: *mut U,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<T, U>,
            HashEqHash<T>,
            HashEqEq<T>,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
        bool,
    >
    where
        RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>:
            FindOrPrepareInsertSmall<V, map_slot_type<T, U>, ()> + ToSlot<map_slot_type<T, U>>,
        HashElement<HashEqHash<T>, true, 0>: Call<V, V>,
        FlatHashMapPolicy<T, U>: Value_2<HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>,
        FunctionRef_4: function_ref::New<*mut HashKey<HashEqHash<T>, V, true, 0>, HashKey<HashEqHash<T>, V, true, 0>>,
        EqualElement<V, HashEqEq<T>>: Call_2<T, *const T, U, bool, T, *const T, *mut U>,
        *mut pair<T, U>: ConstructAt<V, U, *mut V, *mut U> + ConstructAt<V, U, *mut V, *mut U>,
    {
        Self::insert_or_assign_impl::<V>(this, k, v)
    }

    #[inline]
    pub unsafe fn try_emplace_ptr_ref<Args0: Copy>(
        this: *mut Self,
        k: *mut T,
        args: *mut U,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<T, U>,
            HashEqHash<T>,
            HashEqEq<T>,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
        bool,
    >
    where
        RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>:
            FindOrPrepareInsertSmall<T, map_slot_type<T, U>, ()> + ToSlot<map_slot_type<T, U>>,
        HashElement<HashEqHash<T>, true, 0>: Call<T, T>,
        FlatHashMapPolicy<T, U>: Value_2<HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>,
        FunctionRef_4: function_ref::New<*mut HashKey<HashEqHash<T>, T, true, 0>, HashKey<HashEqHash<T>, T, true, 0>>,
        EqualElement<T, HashEqEq<T>>: Call_2<T, *const T, U, bool, T, *const T, *mut U>,
        *mut pair<T, U>: ConstructAt<T, U, *mut T, Args0> + ConstructAt<T, U, *mut T, Args0>,
    {
        Self::try_emplace_impl_ptr_ref::<Args0>(this, k, args)
    }

    #[inline]
    pub unsafe fn index_ptr_ref(this: *mut Self, key: *mut T) -> *mut U
    where
        RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>:
            FindOrPrepareInsertSmall<T, map_slot_type<T, U>, ()> + ToSlot<map_slot_type<T, U>>,
        HashElement<HashEqHash<T>, true, 0>: Call<T, T>,
        FlatHashMapPolicy<T, U>: Value_2<HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>,
        allocator_traits<ZoneAllocator<pair<T, U>>>: Construct_2<
                *mut ZoneAllocator<pair<T, U>>,
                pair<T, U>,
                piecewise_construct_t,
                tuple<*mut T>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<*mut T>,
                tuple_5,
            > + Construct_2<
                *mut ZoneAllocator<pair<T, U>>,
                pair<T, U>,
                piecewise_construct_t,
                tuple<*mut T>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<*mut T>,
                tuple_5,
            >,
        *mut T: ForwardAsTuple<*mut T>,
        FunctionRef_4: function_ref::New<*mut HashKey<HashEqHash<T>, T, true, 0>, HashKey<HashEqHash<T>, T, true, 0>>,
        EqualElement<T, HashEqEq<T>>: Call_2<T, *const T, U, bool, T, *const T, *mut U>,
    {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<T, U>(RawHashSetZoneAllocator::<
            FlatHashMapPolicy<T, U>,
            HashEqHash<T>,
            HashEqEq<T>,
            ZoneAllocator<pair<T, U>>,
        >::unchecked_deref(Self::try_emplace::<T, *mut T>(this, key).first))
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl<V: Copy>(
        this: *mut Self,
        k: *mut V,
        v: *mut U,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<T, U>,
            HashEqHash<T>,
            HashEqEq<T>,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
        bool,
    >
    where
        RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>:
            FindOrPrepareInsertSmall<V, map_slot_type<T, U>, ()> + ToSlot<map_slot_type<T, U>>,
        HashElement<HashEqHash<T>, true, 0>: Call<V, V>,
        FlatHashMapPolicy<T, U>: Value_2<HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>,
        FunctionRef_4: function_ref::New<*mut HashKey<HashEqHash<T>, V, true, 0>, HashKey<HashEqHash<T>, V, true, 0>>,
        EqualElement<V, HashEqEq<T>>: Call_2<T, *const T, U, bool, T, *const T, *mut U>,
        *mut pair<T, U>: ConstructAt<V, U, *mut V, *mut U> + ConstructAt<V, U, *mut V, *mut U>,
    {
        let res = RawHashSetZoneAllocator::<
            FlatHashMapPolicy<T, U>,
            HashEqHash<T>,
            HashEqEq<T>,
            ZoneAllocator<pair<T, U>>,
        >::find_or_prepare_insert::<V, map_slot_type<T, U>, (), FlatHashMapPolicyBase>(
            this as *mut RawHashSetZoneAllocator<
                FlatHashMapPolicy<T, U>,
                HashEqHash<T>,
                HashEqEq<T>,
                ZoneAllocator<pair<T, U>>,
            >,
            k,
        );
        if res.second {
            RawHashSetZoneAllocator::<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>::emplace_at::<*mut V, U, *mut V, *mut U>(this as *mut RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<T, U>(FlatHashMapPolicy::<T, U>::element(res.first)) = *v;
        }
        pair::with_u1(RawHashSetZoneAllocator::<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>::non_iterable_iterator_at_slot::<map_slot_type<T, U>>(this as *mut RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>, res.first), res.second)
    }

    #[inline]
    pub unsafe fn try_emplace_impl_ptr_ref<Args0: Copy>(
        this: *mut Self,
        k: *mut T,
        args: *mut U,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<T, U>,
            HashEqHash<T>,
            HashEqEq<T>,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
        bool,
    >
    where
        RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>:
            FindOrPrepareInsertSmall<T, map_slot_type<T, U>, ()> + ToSlot<map_slot_type<T, U>>,
        HashElement<HashEqHash<T>, true, 0>: Call<T, T>,
        FlatHashMapPolicy<T, U>: Value_2<HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>,
        FunctionRef_4: function_ref::New<*mut HashKey<HashEqHash<T>, T, true, 0>, HashKey<HashEqHash<T>, T, true, 0>>,
        EqualElement<T, HashEqEq<T>>: Call_2<T, *const T, U, bool, T, *const T, *mut U>,
        *mut pair<T, U>: ConstructAt<T, U, *mut T, Args0> + ConstructAt<T, U, *mut T, Args0>,
    {
        let res = RawHashSetZoneAllocator::<
            FlatHashMapPolicy<T, U>,
            HashEqHash<T>,
            HashEqEq<T>,
            ZoneAllocator<pair<T, U>>,
        >::find_or_prepare_insert::<T, map_slot_type<T, U>, (), FlatHashMapPolicyBase>(
            this as *mut RawHashSetZoneAllocator<
                FlatHashMapPolicy<T, U>,
                HashEqHash<T>,
                HashEqEq<T>,
                ZoneAllocator<pair<T, U>>,
            >,
            k,
        );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            RawHashSetZoneAllocator::<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>::emplace_at::<*mut T, U, *mut T, Args0>(this as *mut RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>, res.first, k, args);
        }
        pair::with_u1(RawHashSetZoneAllocator::<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>::non_iterable_iterator_at_slot::<map_slot_type<T, U>>(this as *mut RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>, res.first), res.second)
    }
}

impl<T: Copy, U: Copy> RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<T, *mut U>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn try_emplace_k_2<K: Copy>(
        this: *mut Self,
        k: *const K,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<T, *mut U>, map_slot_type<T, *mut U>>, bool>
    where
        raw_hash_set<FlatHashMapPolicy<T, *mut U>>: FindOrPrepareInsert<K, map_slot_type<T, *mut U>, (), ()>,
        *mut pair<T, *mut U>: ConstructAt<K, *mut U, *const K, *mut U> + ConstructAt<K, *mut U, *const K, *mut U>,
    {
        Self::try_emplace_impl_2::<K>(this, k)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn index_key_2<K: Copy>(this: *mut Self, key: *const K) -> *mut *mut U
    where
        raw_hash_set<FlatHashMapPolicy<T, *mut U>>: FindOrPrepareInsert<K, map_slot_type<T, *mut U>, (), ()>,
        *mut pair<T, *mut U>: ConstructAt<K, *mut U, *const K, *mut U> + ConstructAt<K, *mut U, *const K, *mut U>,
    {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<T, *mut U>(raw_hash_set::<FlatHashMapPolicy<T, *mut U>>::unchecked_deref(
            Self::try_emplace_k_2::<K>(this, key).first,
        ))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn try_emplace_impl_2<V: Copy>(
        this: *mut Self,
        k: *const V,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<T, *mut U>, map_slot_type<T, *mut U>>, bool>
    where
        raw_hash_set<FlatHashMapPolicy<T, *mut U>>: FindOrPrepareInsert<V, map_slot_type<T, *mut U>, (), ()>,
        *mut pair<T, *mut U>: ConstructAt<V, *mut U, *const V, *mut U> + ConstructAt<V, *mut U, *const V, *mut U>,
    {
        let res = <raw_hash_set<FlatHashMapPolicy<T, *mut U>> as FindOrPrepareInsert<
            V,
            map_slot_type<T, *mut U>,
            (),
            (),
        >>::find_or_prepare_insert(this as *mut raw_hash_set<FlatHashMapPolicy<T, *mut U>>, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // Common case: operator[]
            // Note: This has a different run-time performance characteristic than
            // the other branches, due to the usage of a temporary object. In the
            // event that this causes problems (such as a performance regression or
            // a stack overflow), this branch should be modified or removed.
            raw_hash_set::<FlatHashMapPolicy<T, *mut U>>::emplace_at::<*const V, *mut U, *const V, *mut U>(
                this as *mut raw_hash_set<FlatHashMapPolicy<T, *mut U>>,
                res.first,
                k,
                &mut std::ptr::null_mut::<U>(),
            );
        }
        pair::with_u1(
            raw_hash_set::<FlatHashMapPolicy<T, *mut U>>::non_iterable_iterator_at_slot::<map_slot_type<T, *mut U>>(
                this as *mut raw_hash_set<FlatHashMapPolicy<T, *mut U>>,
                res.first,
            ),
            res.second,
        )
    }
}

impl<K: Copy, T: Copy> RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<K, T>> {
    #[inline]
    pub unsafe fn try_emplace_k(
        this: *mut Self,
        k: *const K,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<K, T>, map_slot_type<K, T>>, bool>
    where
        raw_hash_set<FlatHashMapPolicy<K, T>>:
            FindOrPrepareInsert<K, map_slot_type<K, T>, (), ()> + EmplaceAt<K, T, *const K, tuple_5, tuple<*const K>>,
    {
        Self::try_emplace_impl(this, k)
    }

    #[inline]
    pub unsafe fn index_key(this: *mut Self, key: *const K) -> *mut T
    where
        raw_hash_set<FlatHashMapPolicy<K, T>>:
            FindOrPrepareInsert<K, map_slot_type<K, T>, (), ()> + EmplaceAt<K, T, *const K, tuple_5, tuple<*const K>>,
    {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<K, T>(raw_hash_set::<FlatHashMapPolicy<K, T>>::unchecked_deref(
            Self::try_emplace_k(this, key).first,
        ))
    }
}

impl<K: Copy> RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<K, i32>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn try_emplace_k_3(
        this: *mut Self,
        k: *const K,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<K, i32>, map_slot_type<K, i32>>, bool>
    where
        raw_hash_set<FlatHashMapPolicy<K, i32>>: FindOrPrepareInsert<K, map_slot_type<K, i32>, (), ()>,
        *mut pair<K, i32>: ConstructAt<K, i32, *const K, i32> + ConstructAt<K, i32, *const K, i32>,
    {
        Self::try_emplace_impl_3(this, k)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn index_key_3(this: *mut Self, key: *const K) -> *mut i32
    where
        raw_hash_set<FlatHashMapPolicy<K, i32>>: FindOrPrepareInsert<K, map_slot_type<K, i32>, (), ()>,
        *mut pair<K, i32>: ConstructAt<K, i32, *const K, i32> + ConstructAt<K, i32, *const K, i32>,
    {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<K, i32>(raw_hash_set::<FlatHashMapPolicy<K, i32>>::unchecked_deref(
            Self::try_emplace_k_3(this, key).first,
        ))
    }
}

#[cfg(feature = "v8")]
impl<K: Copy, T: Copy, Params0: Copy, Params1: Copy>
    raw_hash_map<FlatHashMapPolicy<K, T>, Params0, Params1, ZoneAllocator<pair<K, T>>>
{
    #[inline]
    pub unsafe fn try_emplace_2(
        this: *mut Self,
        k: *const K,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<K, T>,
            Params0,
            Params1,
            ZoneAllocator<pair<K, T>>,
            map_slot_type<K, T>,
        >,
        bool,
    >
    where
        RawHashSetZoneAllocator<FlatHashMapPolicy<K, T>, Params0, Params1, ZoneAllocator<pair<K, T>>>:
            FindOrPrepareInsertSmall<K, map_slot_type<K, T>, ()> + ToSlot<map_slot_type<K, T>>,
        HashElement<Params0, true, 0>: Call<K, K>,
        FlatHashMapPolicy<K, T>: Value_2<Params0, Params1, ZoneAllocator<pair<K, T>>>,
        allocator_traits<ZoneAllocator<pair<K, T>>>: Construct_2<
                *mut ZoneAllocator<pair<K, T>>,
                pair<K, T>,
                piecewise_construct_t,
                tuple<*const K>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<*const K>,
                tuple_5,
            > + Construct_2<
                *mut ZoneAllocator<pair<K, T>>,
                pair<K, T>,
                piecewise_construct_t,
                tuple<*const K>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<*const K>,
                tuple_5,
            >,
        FunctionRef_4: function_ref::New<*mut HashKey<Params0, K, true, 0>, HashKey<Params0, K, true, 0>>,
        EqualElement<K, Params1>: Call_2<K, *const K, T, bool, K, *const K, *mut T>,
    {
        Self::try_emplace_impl_2(this, k)
    }

    #[inline]
    pub unsafe fn index(this: *mut Self, key: *mut K) -> *mut T
    where
        RawHashSetZoneAllocator<FlatHashMapPolicy<K, T>, Params0, Params1, ZoneAllocator<pair<K, T>>>:
            FindOrPrepareInsertSmall<K, map_slot_type<K, T>, ()> + ToSlot<map_slot_type<K, T>>,
        HashElement<Params0, true, 0>: Call<K, K>,
        FlatHashMapPolicy<K, T>: Value_2<Params0, Params1, ZoneAllocator<pair<K, T>>>,
        allocator_traits<ZoneAllocator<pair<K, T>>>: Construct_2<
                *mut ZoneAllocator<pair<K, T>>,
                pair<K, T>,
                piecewise_construct_t,
                tuple<*mut K>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<*mut K>,
                tuple_5,
            > + Construct_2<
                *mut ZoneAllocator<pair<K, T>>,
                pair<K, T>,
                piecewise_construct_t,
                tuple<*mut K>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<*mut K>,
                tuple_5,
            >,
        *mut K: ForwardAsTuple<K>,
        FunctionRef_4: function_ref::New<*mut HashKey<Params0, K, true, 0>, HashKey<Params0, K, true, 0>>,
        EqualElement<K, Params1>: Call_2<K, *const K, T, bool, K, *const K, *mut T>,
    {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<K, T>(RawHashSetZoneAllocator::<
            FlatHashMapPolicy<K, T>,
            Params0,
            Params1,
            ZoneAllocator<pair<K, T>>,
        >::unchecked_deref(Self::try_emplace::<K, K>(this, key).first))
    }

    #[inline]
    pub unsafe fn index_2(this: *mut Self, key: *const K) -> *mut T
    where
        RawHashSetZoneAllocator<FlatHashMapPolicy<K, T>, Params0, Params1, ZoneAllocator<pair<K, T>>>:
            FindOrPrepareInsertSmall<K, map_slot_type<K, T>, ()> + ToSlot<map_slot_type<K, T>>,
        HashElement<Params0, true, 0>: Call<K, K>,
        FlatHashMapPolicy<K, T>: Value_2<Params0, Params1, ZoneAllocator<pair<K, T>>>,
        allocator_traits<ZoneAllocator<pair<K, T>>>: Construct_2<
                *mut ZoneAllocator<pair<K, T>>,
                pair<K, T>,
                piecewise_construct_t,
                tuple<*const K>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<*const K>,
                tuple_5,
            > + Construct_2<
                *mut ZoneAllocator<pair<K, T>>,
                pair<K, T>,
                piecewise_construct_t,
                tuple<*const K>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<*const K>,
                tuple_5,
            >,
        FunctionRef_4: function_ref::New<*mut HashKey<Params0, K, true, 0>, HashKey<Params0, K, true, 0>>,
        EqualElement<K, Params1>: Call_2<K, *const K, T, bool, K, *const K, *mut T>,
    {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<K, T>(RawHashSetZoneAllocator::<
            FlatHashMapPolicy<K, T>,
            Params0,
            Params1,
            ZoneAllocator<pair<K, T>>,
        >::unchecked_deref(Self::try_emplace_2(this, key).first))
    }
}

impl<T: Copy> RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<T, i32>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn try_emplace_impl_3(
        this: *mut Self,
        k: *const T,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<T, i32>, map_slot_type<T, i32>>, bool>
    where
        raw_hash_set<FlatHashMapPolicy<T, i32>>: FindOrPrepareInsert<T, map_slot_type<T, i32>, (), ()>,
        *mut pair<T, i32>: ConstructAt<T, i32, *const T, i32> + ConstructAt<T, i32, *const T, i32>,
    {
        let res = <raw_hash_set<FlatHashMapPolicy<T, i32>> as FindOrPrepareInsert<T, map_slot_type<T, i32>, (), ()>>::find_or_prepare_insert(this as *mut raw_hash_set<FlatHashMapPolicy<T, i32>>, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // Common case: operator[]
            // Note: This has a different run-time performance characteristic than
            // the other branches, due to the usage of a temporary object. In the
            // event that this causes problems (such as a performance regression or
            // a stack overflow), this branch should be modified or removed.
            raw_hash_set::<FlatHashMapPolicy<T, i32>>::emplace_at::<*const T, i32, *const T, i32>(
                this as *mut raw_hash_set<FlatHashMapPolicy<T, i32>>,
                res.first,
                k,
                &mut 0,
            );
        }
        pair::with_u1(
            raw_hash_set::<FlatHashMapPolicy<T, i32>>::non_iterable_iterator_at_slot::<map_slot_type<T, i32>>(
                this as *mut raw_hash_set<FlatHashMapPolicy<T, i32>>,
                res.first,
            ),
            res.second,
        )
    }
}

pub trait New<const N: bool>: Sized {
    unsafe fn new() -> Self;
}

impl<T: Copy, U: Copy, const N: bool> New<N> for RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<T, U>>
where
    CommonFields: CreateDefault<N>,
{
    #[inline(always)]
    unsafe fn new() -> Self { RawHashMapFlatHashMapPolicy::<FlatHashMapPolicy<T, U>>::new::<N>() }
}

impl<Policy: Copy, Params0: Copy, const N: bool> New<N> for raw_hash_map_2<Policy, Params0>
where
    CommonFields: CreateDefault<N>,
{
    #[inline(always)]
    unsafe fn new() -> Self { raw_hash_map_2::<Policy, Params0>::new::<N>() }
}

#[cfg(feature = "v8")]
impl New<false> for crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map {
    #[inline(always)]
    unsafe fn new() -> Self {
        crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map::new()
    }
}

pub trait TryEmplaceImpl<K, T, U>: Sized {
    unsafe fn try_emplace_impl(
        this: *mut Self,
        k: *mut K,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<T, U>, map_slot_type<T, U>>, bool>;
}

#[cfg(feature = "v8")]
impl TryEmplaceImpl<*const HeapObjectHeader, *const HeapObjectHeader, *mut HeapEntry>
    for RawHashMapHeapEntryHeapObjectHeader
{
    #[inline(always)]
    unsafe fn try_emplace_impl(
        this: *mut Self,
        k: *mut *const HeapObjectHeader,
    ) -> pair<RawHashSetIteratorHeapObjectHeaderPtrFlatHashMapPolicyHeapEntry, bool> {
        RawHashMapHeapEntryHeapObjectHeader::try_emplace_impl_heap_object_header(this, k)
    }
}

#[cfg(feature = "unittests")]
impl TryEmplaceImpl<*mut Regexp, *mut Regexp, i32> for RawHashMapI32Regexp {
    #[inline(always)]
    unsafe fn try_emplace_impl(this: *mut Self, k: *mut *mut Regexp) -> pair<RawHashSetIteratorRegexp, bool> {
        RawHashMapI32Regexp::try_emplace_impl_regexp(this, k)
    }
}

#[cfg(feature = "unittests")]
impl TryEmplaceImpl<basic_string_view<i8, CharTraitsI8>, basic_string<i8>, UniquePtrMoveOnlyAny>
    for RawHashMapFlatHashMapPolicy<FlatHashMapPolicyMoveOnlyAny>
{
    #[inline(always)]
    unsafe fn try_emplace_impl(
        this: *mut Self,
        k: *mut basic_string_view<i8, CharTraitsI8>,
    ) -> PairRawHashSetIterator_5 {
        RawHashMapFlatHashMapPolicy::<FlatHashMapPolicyMoveOnlyAny>::try_emplace_impl_string_view(this, k)
    }
}
