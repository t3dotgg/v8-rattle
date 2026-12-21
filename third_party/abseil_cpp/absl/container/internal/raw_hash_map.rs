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

use crate::lib::absl::functional::function_ref;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::functional::equal_to;
use crate::lib::memory::{DestroyAt, allocator};
use crate::lib::string::string;
use crate::lib::tuple::{forward_as_tuple_2, tuple_0, tuple_1};
use crate::lib::utility::{PIECEWISE_CONSTRUCT_STATIC, pair};
use crate::lib::vector::vector;
use crate::src::base::iterator;
use crate::src::maglev::maglev_kna_map;
use crate::src::maglev::maglev_kna_map::ForwardAsTuple;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    AssignMove, Destroy, FlatHashMapPolicy, FlatHashMapPolicyBase,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{New, NewMove};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    Call, CallWithValue, EqualElement, HashElement, HashKey, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::hash_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    Apply, CommonFields, ConstructNodeBase, CreateDefault, DestructorImpl, DtorPolicy, EqualTo,
    FindOrPrepareInsertSmall, FindOrPrepareInsertSmallI32, POf, ROf, RawHashSetHash, RawHashSetIteratorZoneAllocator,
    ToSlot, Value, Value_2, raw_hash_set_2, raw_hash_set_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashWithSeed_2};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Node;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{Binding, Scope};
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetStringView;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorNode, RawHashSetIteratorScope, RawHashSetIteratorStringView,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::Symbol;
#[cfg(feature = "torque_base")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorUsizePair, RawHashSetUsize,
};
#[cfg(feature = "unittests")]
use crate::lib::absl::base::fast_type_id::FastTypeIdType;
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicyASTNode, FlatHashMapPolicyMoveOnlyAny,
};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    MapSlotTypeASTNode, MapSlotTypeMoveOnlyAny,
};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetFastTypeIdType, RawHashSetIteratorDFAStateFlatHashMapPolicy, RawHashSetIteratorFastTypeIdType,
    RawHashSetIteratorRegexp, RawHashSetIteratorSnapshotScopeId,
};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::DFAState;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "v8")]
use crate::imports::throw_std_out_of_range;
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::AllocateOp;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle_2;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::{GapMoveTargets, GapMoveTargetsRegister};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabellerNodeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{InlinedAllocation, NodeBase, Phi, ValueNode};
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::TaggedHeapObject;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::ZoneAllocator;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetBasicBlockBasicBlockFlatHashMapPolicy, RawHashSetBlockIndex, RawHashSetHeapObject,
    RawHashSetIteratorBasicBlockFlatHashMapPolicyBasicBlock,
    RawHashSetIteratorBasicBlockFlatHashMapPolicyMaybeSnapshot, RawHashSetIteratorBlockIndex,
    RawHashSetIteratorHeapObject, RawHashSetIteratorHeapObjectHeaderHeapEntry,
    RawHashSetIteratorI32FlatHashMapPolicyGapMoveTargets_2, RawHashSetIteratorI32FlatHashMapPolicyHeapEntry,
    RawHashSetIteratorNodeBaseNodeBase, RawHashSetIteratorPhiFlatHashMapPolicyI32, RawHashSetIteratorPhiPair,
    RawHashSetIteratorStringFlatHashMapPolicyHeapEntry, RawHashSetIteratorValueNodeFlatHashMapPolicyValueNode,
    RawHashSetMaybeSnapshot, RawHashSetPhi, RawHashSetValueNodeValueNodeFlatHashMapPolicy, RawHashSetVariable,
    raw_hash_set,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorI32FlatHashMapPolicyI32, RawHashSetIteratorUsizeFlatHashMapPolicyI32,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::StringHash;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_map<T> {
    pub base: T,
}

rt::derives!([T: Copy] raw_hash_map<T>, base: T);

impl<T: Copy> raw_hash_map<T> {
    #[inline]
    pub unsafe fn new_move<const N: bool, U: Copy, V: Copy, W: Copy>(other: Ptr<Self>) -> Self
    where
        T: NewMove<N, U, V, W, false>,
    {
        Self { base: <T as NewMove<N, U, V, W, false>>::new_move(other.cast()) }
    }

    #[inline]
    pub unsafe fn new<const N: bool>() -> Self
    where
        T: New<N>,
    {
        Self { base: <T as New<N>>::new() }
    }

    /// All `try_emplace()` overloads make the same guarantees regarding rvalue
    /// arguments as `std::unordered_map::try_emplace()`, namely that these
    /// functions will not move from rvalue arguments if insertions do not happen.
    #[inline]
    pub unsafe fn try_emplace<U: Copy, V: Copy, W: Copy>(&self, k: Ptr<U>) -> pair<V, bool>
    where
        Self: TryEmplaceImpl<U, V, W>,
    {
        <Self as TryEmplaceImpl<U, V, W>>::try_emplace_impl(self, k)
    }

    #[inline]
    pub unsafe fn try_emplace_2<U: Copy, V: Copy, W: Copy, X: Copy>(&self, k: Ptr<U>, args: Ptr<V>) -> pair<W, bool>
    where
        Self: TryEmplaceImplValueNode<U, V, W, X, V, ()>,
    {
        <Self as TryEmplaceImplValueNode<U, V, W, X, V, ()>>::try_emplace_impl(self, k, args)
    }

    #[inline]
    pub unsafe fn try_emplace_3<U: Copy, V: Copy>(&self, k: Ptr<U>) -> pair<V, bool>
    where
        Self: TryEmplaceImpl<U, V, Ptr<U>>,
    {
        <Self as TryEmplaceImpl<U, V, Ptr<U>>>::try_emplace_impl(self, k)
    }

    #[inline]
    pub unsafe fn try_emplace_4<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        &self,
        k: Ptr<U>,
        args: Ptr<V>,
    ) -> pair<W, bool>
    where
        Self: TryEmplaceImplValueNode<U, V, W, Ptr<U>, X, Y>,
    {
        <Self as TryEmplaceImplValueNode<U, V, W, Ptr<U>, X, Y>>::try_emplace_impl(self, k, args)
    }

    #[inline]
    pub unsafe fn index<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(&self, key: Ptr<U>) -> Ptr<V>
    where
        T: UncheckedDeref<X, W, V>,
        Self: TryEmplaceImpl<U, X, Y>,
    {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value_mut(<T as UncheckedDeref<X, W, V>>::unchecked_deref(
            self.try_emplace::<U, X, Y>(key).first,
        ))
    }

    #[inline]
    pub unsafe fn index_flat_hash_map_policy<U: Copy, V: Copy, W: Copy, X: Copy>(&self, key: Ptr<U>) -> Ptr<V>
    where
        T: UncheckedDeref<X, W, V>,
        Self: TryEmplaceImpl<U, X, Ptr<U>>,
    {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value_mut(<T as UncheckedDeref<X, W, V>>::unchecked_deref(
            self.try_emplace_3::<U, X>(key).first,
        ))
    }
}

impl<T: Copy, U: Copy> raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<T, U>>> {
    #[inline]
    pub unsafe fn destroy<const N: u32>(&self)
    where
        DtorPolicy: ROf<N, 8>,
    {
        raw_hash_set_2::<FlatHashMapPolicy<T, U>>::destroy::<N>(self);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy_3(&self) { raw_hash_set_2::<FlatHashMapPolicy<T, U>>::destroy_3::<8, 4>(self); }

    #[inline]
    pub unsafe fn destroy_2(&self)
    where
        raw_hash_set_2<FlatHashMapPolicy<T, U>>: POf,
    {
        raw_hash_set_2::<FlatHashMapPolicy<T, U>>::destroy_2(self);
    }

    #[inline]
    pub unsafe fn try_emplace_impl<K: Copy, V: Copy, W: Copy>(
        &self,
        k: Ptr<V>,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<T, U>, map_slot_type<T, U>>, bool>
    where
        raw_hash_set_2<FlatHashMapPolicy<T, U>>: FindOrPrepareInsertSmallI32<V, map_slot_type<T, U>>
            + EqualTo<V, map_slot_type<T, U>, V>
            + ConstructNodeBase<T, U, V, tuple_0, tuple_1<Ptr<V>>>,
        HashElement<W, true, 0>: Call<V, V>,
        FlatHashMapPolicy<T, U>: Value,
        Ptr<V>: ForwardAsTuple<K>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<W, V, true, 0>, HashKey<W, V, true, 0>>,
    {
        let res = self.find_or_prepare_insert::<V, map_slot_type<T, U>, W>(k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            self.emplace_at_tuple::<tuple_0, V>(
                res.first,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut <Ptr<V> as ForwardAsTuple<K>>::forward_as_tuple(k)),
                Ptr::to(&mut forward_as_tuple_2()),
            );
        }
        pair::with_u1(self.non_iterable_iterator_at_slot::<map_slot_type<T, U>>(res.first), res.second)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, Params0: Copy, Params1: Copy>
    raw_hash_map<raw_hash_set<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>>
{
    #[inline]
    pub unsafe fn construct<const N: bool>(&self, p1: usize, p2: Params0, p3: Params1, p4: ZoneAllocator<pair<T, U>>)
    where
        CommonFields: CreateDefault<N>,
        FlatHashMapPolicy<T, U>: Value_2<Params0, Params1, ZoneAllocator<pair<T, U>>>,
    {
        raw_hash_set::<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>::construct_with_reservation_size::<N, map_slot_type<T, U>>(self, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        raw_hash_set<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>: POf,
    {
        raw_hash_set::<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>::destroy_2(self);
    }

    #[inline]
    pub unsafe fn at_mut<K: Copy>(&self, key: Ptr<K>) -> Ptr<U>
    where
        hash_policy_traits<FlatHashMapPolicy<T, U>>:
            Apply<Ptr<EqualElement<K, Params1>>, pair<T, U>, bool, EqualElement<K, Params1>, Ptr<pair<T, U>>, ()>,
        raw_hash_set<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>: ToSlot<map_slot_type<T, U>>,
        HashElement<Params0, true, 0>: Call<K, K>,
    {
        let it = self.find_mut::<K, map_slot_type<T, U>, ()>(key);
        if raw_hash_set::unchecked_equals(it, self.end_mut::<map_slot_type<T, U>>()) {
            throw_std_out_of_range(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value_mut(raw_hash_set::unchecked_deref(it))
    }

    #[inline]
    pub unsafe fn try_emplace_impl<K: Copy, V: Copy>(
        &self,
        k: Ptr<V>,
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
        raw_hash_set<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>:
            FindOrPrepareInsert<V, map_slot_type<T, U>, ()>,
        pair<T, U>: maglev_kna_map::New<V, Ptr<V>> + maglev_kna_map::New<V, Ptr<V>>,
        Ptr<V>: ForwardAsTuple<K>,
    {
        let res = <raw_hash_set<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>> as FindOrPrepareInsert<V, map_slot_type<T, U>, ()>>::find_or_prepare_insert(self, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            self.emplace_at_piecewise_construct_t::<V>(
                res.first,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut <Ptr<V> as ForwardAsTuple<K>>::forward_as_tuple(k)),
                Ptr::to(&mut forward_as_tuple_2()),
            );
        }
        pair::with_u1(self.non_iterable_iterator_at_slot::<map_slot_type<T, U>>(res.first), res.second)
    }

    #[inline]
    pub unsafe fn try_emplace_impl_2<Args0: Copy, V: Copy, W: Copy>(
        &self,
        k: Ptr<T>,
        args: Ptr<V>,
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
        raw_hash_set<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>:
            FindOrPrepareInsertSmall<T, map_slot_type<T, U>> + ToSlot<map_slot_type<T, U>>,
        HashElement<Params0, true, 0>: Call<T, T>,
        FlatHashMapPolicy<T, U>: Value_2<Params0, Params1, ZoneAllocator<pair<T, U>>>,
        hash_policy_traits<FlatHashMapPolicy<T, U>>:
            Apply<Ptr<EqualElement<T, Params1>>, pair<T, U>, bool, EqualElement<T, Params1>, Ptr<pair<T, U>>, W>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<Params0, T, true, 0>, HashKey<Params0, T, true, 0>>,
        pair<T, U>: iterator::New<T, V, Ptr<T>, Args0> + iterator::New<T, V, Ptr<T>, Args0>,
    {
        let res = self.find_or_prepare_insert::<T, map_slot_type<T, U>, W>(k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            self.emplace_at::<Ptr<T>, Args0, T, V>(res.first, k, args);
        }
        pair::with_u1(self.non_iterable_iterator_at_slot::<map_slot_type<T, U>>(res.first), res.second)
    }
}

impl<Policy: Copy, Params0: Copy> raw_hash_map<RawHashSetHash<Policy, Params0>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        RawHashSetHash<Policy, Params0>: DestructorImpl,
    {
        RawHashSetHash::<Policy, Params0>::destroy(self);
    }
}

#[cfg(feature = "v8")]
pub type RawHashMapI32 = raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargets<Register>>>>;

#[cfg(feature = "v8")]
pub type RawHashMapI32_2 = raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargets<XMMRegister>>>>;

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    raw_hash_map<raw_hash_set<FlatHashMapPolicy<T, U>, Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>>
{
    #[inline]
    pub unsafe fn destroy_2(&self)
    where
        raw_hash_set<FlatHashMapPolicy<T, U>, Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>: POf,
    {
        raw_hash_set::<FlatHashMapPolicy<T, U>, Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>::destroy(self);
    }

    #[inline]
    pub unsafe fn destroy_3(&self)
    where
        raw_hash_set<FlatHashMapPolicy<T, U>, Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>: POf,
    {
        raw_hash_set::<FlatHashMapPolicy<T, U>, Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>::destroy_3(self);
    }
}

#[cfg(feature = "v8")]
pub type RawHashMapUsize = raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<usize, Handle_2<HeapNumber>>>>;

#[cfg(feature = "v8")]
impl<T: Copy> raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>>> {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        raw_hash_set_2<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>>: POf,
        Ptr<T>: DestroyAt<()>,
    {
        raw_hash_set_2::<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>>::assign_move(self, other.cast());
        self.p()
    }
}

impl<T: Copy, U: Copy, const N: u32> Destroy<N> for raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<T, U>>>
where
    DtorPolicy: ROf<N, 8>,
{
    #[inline(always)]
    unsafe fn destroy(&self) { raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<T, U>>>::destroy::<N>(self) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, Params0: Copy, Params1: Copy> Destroy<0>
    for raw_hash_map<raw_hash_set<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>>
where
    raw_hash_set<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>: POf,
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        raw_hash_map::<raw_hash_set<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>>::destroy(
            self,
        )
    }
}

impl<Policy: Copy, Params0: Copy> Destroy<0> for raw_hash_map<RawHashSetHash<Policy, Params0>>
where
    RawHashSetHash<Policy, Params0>: DestructorImpl,
{
    #[inline(always)]
    unsafe fn destroy(&self) { raw_hash_map::<RawHashSetHash<Policy, Params0>>::destroy(self) }
}

#[cfg(feature = "v8")]
impl<T: Copy> AssignMove for raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>>>
where
    raw_hash_set_2<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>>: POf,
    Ptr<T>: DestroyAt<()>,
{
    #[inline(always)]
    unsafe fn assign_move(
        &self,
        other: Ptr<raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>>>>,
    ) -> Ptr<raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>>>> {
        raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>>>::assign_move(
            self, other,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(raw_hash_map<RawHashSetHeapObject> as Destroy<0>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_map<RawHashSetBlockIndex> as AssignMove: assign_move(&self, other: Ptr<raw_hash_map<RawHashSetBlockIndex>>) -> Ptr<raw_hash_map<RawHashSetBlockIndex>> = Self::assign_move);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    raw_hash_map<
        raw_hash_set<
            FlatHashMapPolicy<Ptr<T>, U>,
            HashEqHash<Ptr<T>>,
            HashEqEq<Ptr<T>>,
            ZoneAllocator<pair<Ptr<T>, U>>,
        >,
    >
{
    #[inline]
    pub unsafe fn insert_or_assign<V: Copy>(
        &self,
        k: Ptr<Ptr<V>>,
        v: Ptr<U>,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<Ptr<T>, U>,
            HashEqHash<Ptr<T>>,
            HashEqEq<Ptr<T>>,
            ZoneAllocator<pair<Ptr<T>, U>>,
            map_slot_type<Ptr<T>, U>,
        >,
        bool,
    >
    where
        raw_hash_set<
            FlatHashMapPolicy<Ptr<T>, U>,
            HashEqHash<Ptr<T>>,
            HashEqEq<Ptr<T>>,
            ZoneAllocator<pair<Ptr<T>, U>>,
        >: FindOrPrepareInsertSmall<Ptr<V>, map_slot_type<Ptr<T>, U>> + ToSlot<map_slot_type<Ptr<T>, U>>,
        HashEqHash<Ptr<T>>: HashWithSeed_2<V, Ptr<V>>,
        FlatHashMapPolicy<Ptr<T>, U>: Value_2<HashEqHash<Ptr<T>>, HashEqEq<Ptr<T>>, ZoneAllocator<pair<Ptr<T>, U>>>,
        HashEqEq<Ptr<T>>: CallWithValue<T, V, Ptr<V>>,
        FunctionRef<unsafe fn(usize, usize) -> usize>: function_ref::New<
                HashKey<HashEqHash<Ptr<T>>, Ptr<V>, true, 0>,
                HashKey<HashEqHash<Ptr<T>>, Ptr<V>, true, 0>,
            >,
        pair<Ptr<T>, U>: iterator::New<Ptr<V>, U, Ptr<Ptr<V>>, Ptr<U>> + iterator::New<Ptr<V>, U, Ptr<Ptr<V>>, Ptr<U>>,
    {
        self.insert_or_assign_impl::<V>(k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl<V: Copy>(
        &self,
        k: Ptr<Ptr<V>>,
        v: Ptr<U>,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<Ptr<T>, U>,
            HashEqHash<Ptr<T>>,
            HashEqEq<Ptr<T>>,
            ZoneAllocator<pair<Ptr<T>, U>>,
            map_slot_type<Ptr<T>, U>,
        >,
        bool,
    >
    where
        raw_hash_set<
            FlatHashMapPolicy<Ptr<T>, U>,
            HashEqHash<Ptr<T>>,
            HashEqEq<Ptr<T>>,
            ZoneAllocator<pair<Ptr<T>, U>>,
        >: FindOrPrepareInsertSmall<Ptr<V>, map_slot_type<Ptr<T>, U>> + ToSlot<map_slot_type<Ptr<T>, U>>,
        HashEqHash<Ptr<T>>: HashWithSeed_2<V, Ptr<V>>,
        FlatHashMapPolicy<Ptr<T>, U>: Value_2<HashEqHash<Ptr<T>>, HashEqEq<Ptr<T>>, ZoneAllocator<pair<Ptr<T>, U>>>,
        HashEqEq<Ptr<T>>: CallWithValue<T, V, Ptr<V>>,
        FunctionRef<unsafe fn(usize, usize) -> usize>: function_ref::New<
                HashKey<HashEqHash<Ptr<T>>, Ptr<V>, true, 0>,
                HashKey<HashEqHash<Ptr<T>>, Ptr<V>, true, 0>,
            >,
        pair<Ptr<T>, U>: iterator::New<Ptr<V>, U, Ptr<Ptr<V>>, Ptr<U>> + iterator::New<Ptr<V>, U, Ptr<Ptr<V>>, Ptr<U>>,
    {
        let res = self.find_or_prepare_insert::<Ptr<V>, map_slot_type<Ptr<T>, U>, ()>(k);
        if res.second {
            self.emplace_at::<Ptr<Ptr<V>>, Ptr<U>, Ptr<V>, U>(res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value_mut(FlatHashMapPolicy::element(res.first)).m() = *v;
        }
        pair::with_u1(self.non_iterable_iterator_at_slot::<map_slot_type<Ptr<T>, U>>(res.first), res.second)
    }
}

impl<T: Copy, U: Copy> raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<T, Ptr<U>>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn try_emplace_impl_2<V: Copy, W: Copy>(
        &self,
        k: Ptr<T>,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<T, Ptr<U>>, map_slot_type<T, Ptr<U>>>, bool>
    where
        raw_hash_set_2<FlatHashMapPolicy<T, Ptr<U>>>:
            FindOrPrepareInsertSmallI32<T, map_slot_type<T, Ptr<U>>> + EqualTo<T, map_slot_type<T, Ptr<U>>, T>,
        HashElement<V, true, 0>: Call<T, T>,
        FlatHashMapPolicy<T, Ptr<U>>: Value,
        pair<T, Ptr<U>>: iterator::New<T, Ptr<U>, Ptr<W>, Ptr<U>> + iterator::New<T, Ptr<U>, Ptr<W>, Ptr<U>>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<V, T, true, 0>, HashKey<V, T, true, 0>>,
    {
        let res = self.find_or_prepare_insert::<T, map_slot_type<T, Ptr<U>>, V>(k);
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
            self.emplace_at::<Ptr<W>, Ptr<U>, Ptr<U>>(res.first, k, Ptr::to(&mut Ptr::null()));
        }
        pair::with_u1(self.non_iterable_iterator_at_slot::<map_slot_type<T, Ptr<U>>>(res.first), res.second)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<T, i32>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn try_emplace_impl_2<U: Copy, V: Copy>(
        &self,
        k: Ptr<T>,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<T, i32>, map_slot_type<T, i32>>, bool>
    where
        raw_hash_set_2<FlatHashMapPolicy<T, i32>>:
            FindOrPrepareInsertSmallI32<T, map_slot_type<T, i32>> + EqualTo<T, map_slot_type<T, i32>, T>,
        HashElement<U, true, 0>: Call<T, T>,
        FlatHashMapPolicy<T, i32>: Value,
        pair<T, i32>: iterator::New<T, i32, Ptr<V>, i32> + iterator::New<T, i32, Ptr<V>, i32>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<U, T, true, 0>, HashKey<U, T, true, 0>>,
    {
        let res = self.find_or_prepare_insert::<T, map_slot_type<T, i32>, U>(k);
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
            self.emplace_at::<Ptr<V>, i32, i32>(res.first, k, Ptr::to(&mut 0));
        }
        pair::with_u1(self.non_iterable_iterator_at_slot::<map_slot_type<T, i32>>(res.first), res.second)
    }
}

#[cfg(feature = "v8")]
impl raw_hash_map<RawHashSetBasicBlockBasicBlockFlatHashMapPolicy> {
    #[inline]
    pub unsafe fn try_emplace_impl_3<T: Copy>(
        &self,
        k: Ptr<Ptr<BasicBlock>>,
    ) -> pair<RawHashSetIteratorBasicBlockFlatHashMapPolicyBasicBlock, bool>
    where
        Ptr<Ptr<BasicBlock>>: ForwardAsTuple<Ptr<T>>,
    {
        let res = self.find_or_prepare_insert_basic_block_flat_hash_map_policy_2(k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            self.emplace_at_piecewise_construct_t::<Ptr<BasicBlock>>(
                res.first,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut <Ptr<Ptr<BasicBlock>> as ForwardAsTuple<Ptr<T>>>::forward_as_tuple(k)),
                Ptr::to(&mut forward_as_tuple_2()),
            );
        }
        pair::with_u1(
            self.non_iterable_iterator_at_slot::<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>>(res.first),
            res.second,
        )
    }
}

pub trait TryEmplaceImpl<T, U, K>: Sized {
    unsafe fn try_emplace_impl(&self, k: Ptr<T>) -> pair<U, bool>;
}

pub trait TryEmplaceImplValueNode<T, U, V, K, Args0, W>: Sized {
    unsafe fn try_emplace_impl(&self, k: Ptr<T>, args: Ptr<U>) -> pair<V, bool>;
}

pub trait UncheckedDeref<T, U, V>: Sized {
    unsafe fn unchecked_deref(it: T) -> Ptr<pair<U, V>>;
}

pub trait FindOrPrepareInsert<K, T, U>: Sized {
    unsafe fn find_or_prepare_insert(&self, key: Ptr<K>) -> pair<Ptr<T>, bool>;
}

#[cfg(feature = "unittests")]
rt::forward!(raw_hash_map<RawHashSetFastTypeIdType> as TryEmplaceImpl<FastTypeIdType, RawHashSetIteratorFastTypeIdType, Ptr<FastTypeIdType>>: try_emplace_impl(&self, k: Ptr<FastTypeIdType>) -> pair<RawHashSetIteratorFastTypeIdType, bool> = Self::try_emplace_impl_fast_type_id_type);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>>> as TryEmplaceImpl<Ptr<HeapObjectHeader>, RawHashSetIteratorHeapObjectHeaderHeapEntry, Ptr<HeapObjectHeader>>: try_emplace_impl(&self, k: Ptr<Ptr<HeapObjectHeader>>) -> pair<RawHashSetIteratorHeapObjectHeaderHeapEntry, bool> = Self::try_emplace_impl_2::<HashEqHash<Ptr<HeapObjectHeader>>, HeapObjectHeader>);
#[cfg(feature = "redline")]
rt::forward!(raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<Ptr<Node>, Ptr<Node>>>> as TryEmplaceImpl<Ptr<Node>, RawHashSetIteratorNode, Ptr<Ptr<Node>>>: try_emplace_impl(&self, k: Ptr<Ptr<Node>>) -> pair<RawHashSetIteratorNode, bool> = Self::try_emplace_impl_2::<HashEqHash<Ptr<Node>>, Ptr<Node>>);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<i32, Ptr<HeapEntry>>>> as TryEmplaceImpl<i32, RawHashSetIteratorI32FlatHashMapPolicyHeapEntry, Ptr<i32>>: try_emplace_impl(&self, k: Ptr<i32>) -> pair<RawHashSetIteratorI32FlatHashMapPolicyHeapEntry, bool> = Self::try_emplace_impl_2::<Hash<i32>, i32>);
#[cfg(feature = "redline")]
rt::forward!(raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<string_view, Ptr<Binding>>>> as TryEmplaceImpl<string_view, RawHashSetIteratorStringView, Ptr<string_view>>: try_emplace_impl(&self, k: Ptr<string_view>) -> pair<RawHashSetIteratorStringView, bool> = Self::try_emplace_impl_2::<StringHash, string_view>);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>> as TryEmplaceImpl<SnapshotScopeId, RawHashSetIteratorSnapshotScopeId, Ptr<SnapshotScopeId>>: try_emplace_impl(&self, k: Ptr<SnapshotScopeId>) -> pair<RawHashSetIteratorSnapshotScopeId, bool> = Self::try_emplace_impl_2::<Hash<SnapshotScopeId>, SnapshotScopeId>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    TryEmplaceImpl<
        Ptr<AllocateOp>,
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<Ptr<AllocateOp>, T>,
            HashEqHash<Ptr<AllocateOp>>,
            HashEqEq<Ptr<AllocateOp>>,
            ZoneAllocator<pair<Ptr<AllocateOp>, T>>,
            map_slot_type<Ptr<AllocateOp>, T>,
        >,
        Ptr<U>,
    >
    for raw_hash_map<
        raw_hash_set<
            FlatHashMapPolicy<Ptr<AllocateOp>, T>,
            HashEqHash<Ptr<AllocateOp>>,
            HashEqEq<Ptr<AllocateOp>>,
            ZoneAllocator<pair<Ptr<AllocateOp>, T>>,
        >,
    >
where
    raw_hash_set<
        FlatHashMapPolicy<Ptr<AllocateOp>, T>,
        HashEqHash<Ptr<AllocateOp>>,
        HashEqEq<Ptr<AllocateOp>>,
        ZoneAllocator<pair<Ptr<AllocateOp>, T>>,
    >: ToSlot<map_slot_type<Ptr<AllocateOp>, T>>,
    FlatHashMapPolicy<Ptr<AllocateOp>, T>:
        Value_2<HashEqHash<Ptr<AllocateOp>>, HashEqEq<Ptr<AllocateOp>>, ZoneAllocator<pair<Ptr<AllocateOp>, T>>>,
    pair<Ptr<AllocateOp>, T>: maglev_kna_map::New<Ptr<AllocateOp>, Ptr<Ptr<AllocateOp>>>
        + maglev_kna_map::New<Ptr<AllocateOp>, Ptr<Ptr<AllocateOp>>>,
    Ptr<Ptr<AllocateOp>>: ForwardAsTuple<Ptr<U>>,
{
    #[inline(always)]
    unsafe fn try_emplace_impl(
        &self,
        k: Ptr<Ptr<AllocateOp>>,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<Ptr<AllocateOp>, T>,
            HashEqHash<Ptr<AllocateOp>>,
            HashEqEq<Ptr<AllocateOp>>,
            ZoneAllocator<pair<Ptr<AllocateOp>, T>>,
            map_slot_type<Ptr<AllocateOp>, T>,
        >,
        bool,
    > {
        raw_hash_map::<
            raw_hash_set<
                FlatHashMapPolicy<Ptr<AllocateOp>, T>,
                HashEqHash<Ptr<AllocateOp>>,
                HashEqEq<Ptr<AllocateOp>>,
                ZoneAllocator<pair<Ptr<AllocateOp>, T>>,
            >,
        >::try_emplace_impl::<Ptr<U>, Ptr<AllocateOp>>(self, k)
    }
}

#[cfg(feature = "v8")]
rt::forward!(raw_hash_map<RawHashSetVariable> as TryEmplaceImpl<BlockIndex, RawHashSetIteratorBlockIndex, BlockIndex>: try_emplace_impl(&self, k: Ptr<BlockIndex>) -> pair<RawHashSetIteratorBlockIndex, bool> = Self::try_emplace_impl::<BlockIndex, BlockIndex>);

#[cfg(feature = "v8")]
impl<T: Copy>
    TryEmplaceImpl<
        OpIndex,
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<OpIndex, T>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            ZoneAllocator<pair<OpIndex, T>>,
            map_slot_type<OpIndex, T>,
        >,
        Ptr<OpIndex>,
    >
    for raw_hash_map<
        raw_hash_set<FlatHashMapPolicy<OpIndex, T>, Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, T>>>,
    >
where
    raw_hash_set<FlatHashMapPolicy<OpIndex, T>, Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, T>>>:
        FindOrPrepareInsertSmall<OpIndex, map_slot_type<OpIndex, T>> + ToSlot<map_slot_type<OpIndex, T>>,
    FlatHashMapPolicy<OpIndex, T>: Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, T>>>,
    pair<OpIndex, T>: maglev_kna_map::New<OpIndex, Ptr<OpIndex>> + maglev_kna_map::New<OpIndex, Ptr<OpIndex>>,
{
    #[inline(always)]
    unsafe fn try_emplace_impl(
        &self,
        k: Ptr<OpIndex>,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<OpIndex, T>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            ZoneAllocator<pair<OpIndex, T>>,
            map_slot_type<OpIndex, T>,
        >,
        bool,
    > {
        raw_hash_map::<
            raw_hash_set<
                FlatHashMapPolicy<OpIndex, T>,
                Hash<OpIndex>,
                equal_to<OpIndex>,
                ZoneAllocator<pair<OpIndex, T>>,
            >,
        >::try_emplace_impl::<Ptr<OpIndex>, OpIndex>(self, k)
    }
}

#[cfg(feature = "v8")]
rt::forward!(raw_hash_map<RawHashSetMaybeSnapshot> as TryEmplaceImpl<Ptr<BasicBlock>, RawHashSetIteratorBasicBlockFlatHashMapPolicyMaybeSnapshot, Ptr<Ptr<BasicBlock>>>: try_emplace_impl(&self, k: Ptr<Ptr<BasicBlock>>) -> pair<RawHashSetIteratorBasicBlockFlatHashMapPolicyMaybeSnapshot, bool> = Self::try_emplace_impl::<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>);

#[cfg(feature = "v8")]
impl<T: Copy>
    TryEmplaceImpl<
        Ptr<InlinedAllocation>,
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<Ptr<InlinedAllocation>, T>,
            HashEqHash<Ptr<InlinedAllocation>>,
            HashEqEq<Ptr<InlinedAllocation>>,
            ZoneAllocator<pair<Ptr<InlinedAllocation>, T>>,
            map_slot_type<Ptr<InlinedAllocation>, T>,
        >,
        Ptr<Ptr<InlinedAllocation>>,
    >
    for raw_hash_map<
        raw_hash_set<
            FlatHashMapPolicy<Ptr<InlinedAllocation>, T>,
            HashEqHash<Ptr<InlinedAllocation>>,
            HashEqEq<Ptr<InlinedAllocation>>,
            ZoneAllocator<pair<Ptr<InlinedAllocation>, T>>,
        >,
    >
where
    raw_hash_set<
        FlatHashMapPolicy<Ptr<InlinedAllocation>, T>,
        HashEqHash<Ptr<InlinedAllocation>>,
        HashEqEq<Ptr<InlinedAllocation>>,
        ZoneAllocator<pair<Ptr<InlinedAllocation>, T>>,
    >: ToSlot<map_slot_type<Ptr<InlinedAllocation>, T>>,
    FlatHashMapPolicy<Ptr<InlinedAllocation>, T>: Value_2<
            HashEqHash<Ptr<InlinedAllocation>>,
            HashEqEq<Ptr<InlinedAllocation>>,
            ZoneAllocator<pair<Ptr<InlinedAllocation>, T>>,
        >,
    pair<Ptr<InlinedAllocation>, T>: maglev_kna_map::New<Ptr<InlinedAllocation>, Ptr<Ptr<InlinedAllocation>>>
        + maglev_kna_map::New<Ptr<InlinedAllocation>, Ptr<Ptr<InlinedAllocation>>>,
{
    #[inline(always)]
    unsafe fn try_emplace_impl(
        &self,
        k: Ptr<Ptr<InlinedAllocation>>,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<Ptr<InlinedAllocation>, T>,
            HashEqHash<Ptr<InlinedAllocation>>,
            HashEqEq<Ptr<InlinedAllocation>>,
            ZoneAllocator<pair<Ptr<InlinedAllocation>, T>>,
            map_slot_type<Ptr<InlinedAllocation>, T>,
        >,
        bool,
    > {
        raw_hash_map::<
            raw_hash_set<
                FlatHashMapPolicy<Ptr<InlinedAllocation>, T>,
                HashEqHash<Ptr<InlinedAllocation>>,
                HashEqEq<Ptr<InlinedAllocation>>,
                ZoneAllocator<pair<Ptr<InlinedAllocation>, T>>,
            >,
        >::try_emplace_impl::<Ptr<Ptr<InlinedAllocation>>, Ptr<InlinedAllocation>>(self, k)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    TryEmplaceImpl<
        Ptr<Phi>,
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<Ptr<T>, U>,
            HashEqHash<Ptr<T>>,
            HashEqEq<Ptr<T>>,
            ZoneAllocator<pair<Ptr<T>, U>>,
            map_slot_type<Ptr<T>, U>,
        >,
        Ptr<Ptr<Phi>>,
    >
    for raw_hash_map<
        raw_hash_set<
            FlatHashMapPolicy<Ptr<T>, U>,
            HashEqHash<Ptr<T>>,
            HashEqEq<Ptr<T>>,
            ZoneAllocator<pair<Ptr<T>, U>>,
        >,
    >
where
    raw_hash_set<FlatHashMapPolicy<Ptr<T>, U>, HashEqHash<Ptr<T>>, HashEqEq<Ptr<T>>, ZoneAllocator<pair<Ptr<T>, U>>>:
        FindOrPrepareInsert<Ptr<Phi>, map_slot_type<Ptr<T>, U>, ()>,
    pair<Ptr<T>, U>: maglev_kna_map::New<Ptr<Phi>, Ptr<Ptr<Phi>>> + maglev_kna_map::New<Ptr<Phi>, Ptr<Ptr<Phi>>>,
{
    #[inline(always)]
    unsafe fn try_emplace_impl(
        &self,
        k: Ptr<Ptr<Phi>>,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<Ptr<T>, U>,
            HashEqHash<Ptr<T>>,
            HashEqEq<Ptr<T>>,
            ZoneAllocator<pair<Ptr<T>, U>>,
            map_slot_type<Ptr<T>, U>,
        >,
        bool,
    > {
        raw_hash_map::<
            raw_hash_set<
                FlatHashMapPolicy<Ptr<T>, U>,
                HashEqHash<Ptr<T>>,
                HashEqEq<Ptr<T>>,
                ZoneAllocator<pair<Ptr<T>, U>>,
            >,
        >::try_emplace_impl::<Ptr<Ptr<Phi>>, Ptr<Phi>>(self, k)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> TryEmplaceImpl<Ptr<ValueNode>, RawHashSetIteratorValueNodeFlatHashMapPolicyValueNode, Ptr<T>>
    for raw_hash_map<RawHashSetValueNodeValueNodeFlatHashMapPolicy>
where
    Ptr<Ptr<ValueNode>>: ForwardAsTuple<Ptr<T>>,
{
    #[inline(always)]
    unsafe fn try_emplace_impl(
        &self,
        k: Ptr<Ptr<ValueNode>>,
    ) -> pair<RawHashSetIteratorValueNodeFlatHashMapPolicyValueNode, bool> {
        raw_hash_map::<RawHashSetValueNodeValueNodeFlatHashMapPolicy>::try_emplace_impl::<Ptr<T>, Ptr<ValueNode>>(
            self, k,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>>> as TryEmplaceImpl<Ptr<NodeBase>, RawHashSetIteratorNodeBaseNodeBase, Ptr<Ptr<NodeBase>>>: try_emplace_impl(&self, k: Ptr<Ptr<NodeBase>>) -> pair<RawHashSetIteratorNodeBaseNodeBase, bool> = Self::try_emplace_impl::<Ptr<Ptr<NodeBase>>, Ptr<NodeBase>, HashEqHash<Ptr<NodeBase>>>);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_map<raw_hash_set_2<FlatHashMapPolicyASTNode>> as TryEmplaceImpl<i32, raw_hash_set_iterator<FlatHashMapPolicyASTNode, MapSlotTypeASTNode>, Ptr<i32>>: try_emplace_impl(&self, k: Ptr<i32>) -> pair<raw_hash_set_iterator<FlatHashMapPolicyASTNode, MapSlotTypeASTNode>, bool> = Self::try_emplace_impl::<Ptr<i32>, i32, Hash<i32>>);

#[cfg(feature = "v8")]
impl<T: Copy>
    TryEmplaceImpl<
        i32,
        raw_hash_set_iterator<FlatHashMapPolicy<i32, GapMoveTargets<T>>, map_slot_type<i32, GapMoveTargets<T>>>,
        Ptr<i32>,
    > for raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargets<T>>>>
where
    FlatHashMapPolicy<i32, GapMoveTargets<T>>: Value,
{
    #[inline(always)]
    unsafe fn try_emplace_impl(
        &self,
        k: Ptr<i32>,
    ) -> pair<
        raw_hash_set_iterator<FlatHashMapPolicy<i32, GapMoveTargets<T>>, map_slot_type<i32, GapMoveTargets<T>>>,
        bool,
    > {
        raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargets<T>>>>::try_emplace_impl::<
            Ptr<i32>,
            i32,
            Hash<i32>,
        >(self, k)
    }
}

#[cfg(feature = "v8")]
rt::forward!(raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargetsRegister>>> as TryEmplaceImpl<i32, RawHashSetIteratorI32FlatHashMapPolicyGapMoveTargets_2, Ptr<i32>>: try_emplace_impl(&self, k: Ptr<i32>) -> pair<RawHashSetIteratorI32FlatHashMapPolicyGapMoveTargets_2, bool> = Self::try_emplace_impl::<Ptr<i32>, i32, Hash<i32>>);
#[cfg(feature = "redline")]
rt::forward!(raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<Ptr<Scope>, FlatHashSetStringView>>> as TryEmplaceImpl<Ptr<Scope>, RawHashSetIteratorScope, Ptr<Ptr<Scope>>>: try_emplace_impl(&self, k: Ptr<Ptr<Scope>>) -> pair<RawHashSetIteratorScope, bool> = Self::try_emplace_impl::<Ptr<Ptr<Scope>>, Ptr<Scope>, HashEqHash<Ptr<Scope>>>);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_map<raw_hash_set_2<FlatHashMapPolicyMoveOnlyAny>> as TryEmplaceImpl<string_view, raw_hash_set_iterator<FlatHashMapPolicyMoveOnlyAny, MapSlotTypeMoveOnlyAny>, string_view>: try_emplace_impl(&self, k: Ptr<string_view>) -> pair<raw_hash_set_iterator<FlatHashMapPolicyMoveOnlyAny, MapSlotTypeMoveOnlyAny>, bool> = Self::try_emplace_impl::<string_view, string_view, StringHash>);

#[cfg(feature = "v8")]
impl<T: Copy>
    TryEmplaceImpl<
        Ptr<Isolate>,
        raw_hash_set_iterator<
            FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>,
            map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>,
        >,
        Ptr<Ptr<Isolate>>,
    > for raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>>>
where
    FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>: Value,
{
    #[inline(always)]
    unsafe fn try_emplace_impl(
        &self,
        k: Ptr<Ptr<Isolate>>,
    ) -> pair<
        raw_hash_set_iterator<
            FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>,
            map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>,
        >,
        bool,
    > {
        raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>>>::try_emplace_impl::<
            Ptr<Ptr<Isolate>>,
            Ptr<Isolate>,
            HashEqHash<Ptr<Isolate>>,
        >(self, k)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<i32, i32>>> as TryEmplaceImpl<i32, RawHashSetIteratorI32FlatHashMapPolicyI32, Ptr<i32>>: try_emplace_impl(&self, k: Ptr<i32>) -> pair<RawHashSetIteratorI32FlatHashMapPolicyI32, bool> = Self::try_emplace_impl_2::<Hash<i32>, i32>);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<Ptr<DFAState>, i32>>> as TryEmplaceImpl<Ptr<DFAState>, RawHashSetIteratorDFAStateFlatHashMapPolicy, Ptr<Ptr<DFAState>>>: try_emplace_impl(&self, k: Ptr<Ptr<DFAState>>) -> pair<RawHashSetIteratorDFAStateFlatHashMapPolicy, bool> = Self::try_emplace_impl_2::<HashEqHash<Ptr<DFAState>>, Ptr<DFAState>>);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<Ptr<Regexp>, i32>>> as TryEmplaceImpl<Ptr<Regexp>, RawHashSetIteratorRegexp, Ptr<Regexp>>: try_emplace_impl(&self, k: Ptr<Ptr<Regexp>>) -> pair<RawHashSetIteratorRegexp, bool> = Self::try_emplace_impl_2::<HashEqHash<Ptr<Regexp>>, Regexp>);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<usize, i32>>> as TryEmplaceImpl<usize, RawHashSetIteratorUsizeFlatHashMapPolicyI32, Ptr<usize>>: try_emplace_impl(&self, k: Ptr<usize>) -> pair<RawHashSetIteratorUsizeFlatHashMapPolicyI32, bool> = Self::try_emplace_impl_2::<Hash<usize>, usize>);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_map<RawHashSetPhi> as TryEmplaceImplValueNode<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<rt::c_void>, RawHashSetIteratorPhiPair, pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<rt::c_void>, ()>: try_emplace_impl(&self, k: Ptr<pair<Ptr<Phi>, Ptr<BasicBlock>>>, args: Ptr<Ptr<rt::c_void>>) -> pair<RawHashSetIteratorPhiPair, bool> = Self::try_emplace_impl_ptrrtcvoid);

#[cfg(feature = "v8")]
impl<T: Copy, V: Copy, U: Copy, Params0: Copy, Params1: Copy, Args0: Copy, W: Copy>
    TryEmplaceImplValueNode<
        T,
        V,
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<T, U>,
            Params0,
            Params1,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
        Ptr<T>,
        Args0,
        W,
    > for raw_hash_map<raw_hash_set<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>>
where
    raw_hash_set<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>:
        FindOrPrepareInsertSmall<T, map_slot_type<T, U>> + ToSlot<map_slot_type<T, U>>,
    HashElement<Params0, true, 0>: Call<T, T>,
    FlatHashMapPolicy<T, U>: Value_2<Params0, Params1, ZoneAllocator<pair<T, U>>>,
    hash_policy_traits<FlatHashMapPolicy<T, U>>:
        Apply<Ptr<EqualElement<T, Params1>>, pair<T, U>, bool, EqualElement<T, Params1>, Ptr<pair<T, U>>, W>,
    FunctionRef<unsafe fn(usize, usize) -> usize>:
        function_ref::New<HashKey<Params0, T, true, 0>, HashKey<Params0, T, true, 0>>,
    pair<T, U>: iterator::New<T, V, Ptr<T>, Args0> + iterator::New<T, V, Ptr<T>, Args0>,
{
    #[inline(always)]
    unsafe fn try_emplace_impl(
        &self,
        k: Ptr<T>,
        args: Ptr<V>,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<T, U>,
            Params0,
            Params1,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
        bool,
    > {
        raw_hash_map::<raw_hash_set<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>>::try_emplace_impl_2::<Args0, V, W>(self, k, args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<string, Ptr<HeapEntry>>>> as TryEmplaceImpl<Ptr<i8>, RawHashSetIteratorStringFlatHashMapPolicyHeapEntry, Ptr<Ptr<i8>>>: try_emplace_impl(&self, k: Ptr<Ptr<i8>>) -> pair<RawHashSetIteratorStringFlatHashMapPolicyHeapEntry, bool> = Self::try_emplace_impl_string);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_map<RawHashSetHeapObject> as TryEmplaceImpl<TaggedHeapObject, RawHashSetIteratorHeapObject, Ptr<TaggedHeapObject>>: try_emplace_impl(&self, k: Ptr<TaggedHeapObject>) -> pair<RawHashSetIteratorHeapObject, bool> = Self::try_emplace_impl);

#[cfg(feature = "v8")]
impl<T: Copy> TryEmplaceImpl<Ptr<BasicBlock>, RawHashSetIteratorBasicBlockFlatHashMapPolicyBasicBlock, Ptr<T>>
    for raw_hash_map<RawHashSetBasicBlockBasicBlockFlatHashMapPolicy>
where
    Ptr<Ptr<BasicBlock>>: ForwardAsTuple<Ptr<T>>,
{
    #[inline(always)]
    unsafe fn try_emplace_impl(
        &self,
        k: Ptr<Ptr<BasicBlock>>,
    ) -> pair<RawHashSetIteratorBasicBlockFlatHashMapPolicyBasicBlock, bool> {
        raw_hash_map::<RawHashSetBasicBlockBasicBlockFlatHashMapPolicy>::try_emplace_impl_3::<T>(self, k)
    }
}

#[cfg(feature = "v8")]
rt::forward!(raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<Ptr<Phi>, i32>>> as TryEmplaceImplValueNode<Ptr<Phi>, i32, RawHashSetIteratorPhiFlatHashMapPolicyI32, Ptr<Ptr<Phi>>, i32, ()>: try_emplace_impl(&self, k: Ptr<Ptr<Phi>>, args: Ptr<i32>) -> pair<RawHashSetIteratorPhiFlatHashMapPolicyI32, bool> = Self::try_emplace_impl_i32);
#[cfg(feature = "torque_base")]
rt::forward!(raw_hash_map<RawHashSetUsize> as TryEmplaceImpl<pair<usize, Ptr<Symbol>>, RawHashSetIteratorUsizePair, pair<usize, Ptr<Symbol>>>: try_emplace_impl(&self, k: Ptr<pair<usize, Ptr<Symbol>>>) -> pair<RawHashSetIteratorUsizePair, bool> = Self::try_emplace_impl);

#[cfg(feature = "libv8.so")]
#[path = "../../../../../embed/third_party/abseil_cpp/absl/container/internal/raw_hash_map.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
