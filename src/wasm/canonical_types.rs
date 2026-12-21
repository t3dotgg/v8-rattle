// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/canonical-types.cc, src/wasm/canonical-types.h

use std::marker::PhantomData;
use crate::include::v8_callbacks::OOMDetails;
use crate::lib::algorithm::{equal_3, equal_with_last2_and_pred};
use crate::lib::atomic::{AtomicPtr, MEMORY_ORDER_RELAXED};
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::functional::bind_front;
use crate::lib::hash_table::eq_hash_const_iterator;
use crate::lib::memory::allocator;
use crate::lib::tuple::{
    TupleI8ArrayI8Usize, TupleI8ArrayI8Usize_2, TupleI8ArrayI8Usize_3, TupleI8ArrayU32FormattedStringPart,
    TupleI8ArrayUsize_15, TupleImplUsize_2, __tuple_impl_3, __tuple_leaf, tuple, tuple_0, tuple_4,
};
use crate::lib::unordered_set::{UnorderedSetCanonicalGroup, UnorderedSetCanonicalSingletonGroup};
use crate::lib::utility::__integer_sequence_2;
use crate::lib::vector::vector;
use crate::src::base::bounds::is_in_range_3;
use crate::src::base::hashing::{COLLIDING_HASH, Hasher};
use crate::src::base::logging::{check_eq_3, check_lt, unreachable, v8_fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::string_format::FormattedString;
use crate::src::base::strong_alias::{SharedFlag, eq};
use crate::src::base::vector::Vector;
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::globals::{AllocationType, MAX_INT, MAX_UINT32};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::parked_scope::ParkedMutexGuard;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::objects::fixed_array::{DEFAULT_MODE, TaggedArrayBase, WeakFixedArray};
use crate::src::objects::maybe_object::cleared_value;
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::tagged::{Tagged, TaggedUnion};
use crate::src::objects::union::MaybeObject;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::utils::printf;
use crate::src::wasm::std_object_sizes::{content_size, content_size_unordered_set};
use crate::src::wasm::struct_types::{
    BuilderImpl, CanonicalArrayType, CanonicalContType, CanonicalStructType, ComputeOffsets,
};
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalSigBuilder, CanonicalTypeIndex, CanonicalValueType, ModuleTypeIndex, NO_SUPER_TYPE, NO_TYPE,
    TypeIndex, ValueType, ValueTypeBase,
};
use crate::src::wasm::wasm_constants::INVALID_CANONICAL_INDEX;
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_limits::V8_MAX_WASM_TYPES;
use crate::src::wasm::wasm_module::{TypeDefinition, WasmModule};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

/// We use ValueType instances constructed from canonical type indices, so we
/// can't let them get bigger than what we have storage space for.
/// We can raise this limit as long as we have unused bits in the ValueType.
pub const MAX_CANONICAL_TYPES: usize = 2 * V8_MAX_WASM_TYPES;

// We don't want any valid modules to fail canonicalization.
const _: () = assert!(MAX_CANONICAL_TYPES >= V8_MAX_WASM_TYPES);

// We want the invalid index to fail any range checks.
const _: () = assert!(INVALID_CANONICAL_INDEX as usize > MAX_CANONICAL_TYPES);

// Ensure that ValueType can hold all canonical type indexes.
const _: () = assert!(MAX_CANONICAL_TYPES <= (1i32 << ValueTypeBase::NUM_INDEX_BITS) as usize);

/// A singleton class, responsible for isorecursive canonicalization of wasm
/// types.
/// A recursive group is a subsequence of types explicitly marked in the type
/// section of a wasm module. Identical recursive groups have to be canonicalized
/// to a single canonical group. Respective types in two identical groups are
/// considered identical for all purposes.
/// Two groups are considered identical if they have the same shape, and all
/// type indices referenced in the same position in both groups reference:
/// - identical types, if those do not belong to the rec. group,
/// - types in the same relative position in the group, if those belong to the
///   rec. group.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeCanonicalizer {
    pub canonical_supertypes: vector<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>,
    /// Set of all known canonical recgroups of size >=2.
    pub canonical_groups: UnorderedSetCanonicalGroup,
    /// Set of all known canonical recgroups of size 1.
    pub canonical_singleton_groups: UnorderedSetCanonicalSingletonGroup,
    /// Maps canonical indices back to the types.
    pub canonical_types: CanonicalTypeVector,
    pub allocator: AccountingAllocator,
    pub zone: Zone,
    pub mutex: Mutex,
}

impl TypeCanonicalizer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.mutex.destroy();
        self.zone.destroy();
        self.allocator.destroy();
        self.canonical_singleton_groups.destroy();
        self.canonical_groups.destroy();
        self.canonical_supertypes.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalType {
    pub function_sig: Ptr<CanonicalSig>,
    pub supertype: CanonicalTypeIndex,
    pub descriptor: CanonicalTypeIndex,
    pub describes: CanonicalTypeIndex,
    pub kind: CanonicalTypeKind,
    pub is_final: bool,
    pub is_shared: SharedFlag,
}

impl CanonicalType {
    #[inline(always)]
    pub unsafe fn struct_type(&self) -> Ptr<Ptr<CanonicalStructType>> {
        Ptr::new(&raw const self.function_sig as *mut Ptr<CanonicalStructType>)
    }

    #[inline(always)]
    pub unsafe fn array_type(&self) -> Ptr<Ptr<CanonicalArrayType>> {
        Ptr::new(&raw const self.function_sig as *mut Ptr<CanonicalArrayType>)
    }

    #[inline(always)]
    pub unsafe fn cont_type(&self) -> Ptr<Ptr<CanonicalContType>> {
        Ptr::new(&raw const self.function_sig as *mut Ptr<CanonicalContType>)
    }
}

#[repr(i8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CanonicalTypeKind {
    Function,
    Struct,
    Array,
    Cont,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalTypeUnion {
    pub function_sig: Ptr<CanonicalSig>,
}

impl CanonicalTypeUnion {
    #[inline(always)]
    pub unsafe fn struct_type(&self) -> Ptr<Ptr<CanonicalStructType>> {
        Ptr::new(&raw const self.function_sig as *mut Ptr<CanonicalStructType>)
    }

    #[inline(always)]
    pub unsafe fn array_type(&self) -> Ptr<Ptr<CanonicalArrayType>> {
        Ptr::new(&raw const self.function_sig as *mut Ptr<CanonicalArrayType>)
    }

    #[inline(always)]
    pub unsafe fn cont_type(&self) -> Ptr<Ptr<CanonicalContType>> {
        Ptr::new(&raw const self.function_sig as *mut Ptr<CanonicalContType>)
    }
}

impl CanonicalType {
    // 1 unused byte in the struct.

    #[inline]
    pub unsafe fn new(
        sig: Ptr<CanonicalSig>,
        supertype: CanonicalTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) -> Self {
        Self {
            function_sig: sig,
            supertype,
            descriptor: CanonicalTypeIndex { base: NO_TYPE.base },
            describes: CanonicalTypeIndex { base: NO_TYPE.base },
            kind: CanonicalTypeKind::Function,
            is_final,
            is_shared,
        }
    }

    #[inline]
    pub unsafe fn with_type_canonical_struct_type(
        type_: Ptr<CanonicalStructType>,
        supertype: CanonicalTypeIndex,
        descriptor: CanonicalTypeIndex,
        describes: CanonicalTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) -> Self {
        let this = Self {
            function_sig: Ptr::null(),
            supertype,
            descriptor,
            describes,
            kind: CanonicalTypeKind::Struct,
            is_final,
            is_shared,
        };
        *this.struct_type().m() = type_;
        this
    }

    #[inline]
    pub unsafe fn with_type(
        type_: Ptr<CanonicalArrayType>,
        supertype: CanonicalTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) -> Self {
        let this = Self {
            function_sig: Ptr::null(),
            supertype,
            descriptor: CanonicalTypeIndex { base: NO_TYPE.base },
            describes: CanonicalTypeIndex { base: NO_TYPE.base },
            kind: CanonicalTypeKind::Array,
            is_final,
            is_shared,
        };
        *this.array_type().m() = type_;
        this
    }

    #[inline]
    pub unsafe fn with_type_canonical_cont_type(
        type_: Ptr<CanonicalContType>,
        supertype: CanonicalTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) -> Self {
        let this = Self {
            function_sig: Ptr::null(),
            supertype,
            descriptor: CanonicalTypeIndex { base: NO_TYPE.base },
            describes: CanonicalTypeIndex { base: NO_TYPE.base },
            kind: CanonicalTypeKind::Cont,
            is_final,
            is_shared,
        };
        *this.cont_type().m() = type_;
        this
    }
}

/// Define the range of a recursion group; for use in {CanonicalHashing} and
/// {CanonicalEquality}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecursionGroupRange {
    pub first: CanonicalTypeIndex,
    pub last: CanonicalTypeIndex,
}

impl RecursionGroupRange {
    #[inline]
    pub unsafe fn contains(self, index: CanonicalTypeIndex) -> bool {
        is_in_range_3(index.index, self.first.index, self.last.index)
    }
}

/// Support for hashing of recursion groups, where type indexes have to be
/// hashed relative to the recursion group.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalHashing {
    pub hasher: Hasher,
    pub recgroup: RecursionGroupRange,
}

impl CanonicalHashing {
    #[inline]
    pub unsafe fn new(recgroup: RecursionGroupRange) -> Self { Self { hasher: Hasher::new(), recgroup } }

    #[inline]
    pub unsafe fn make_group_relative(&self, index: CanonicalTypeIndex) -> u32 {
        let is_relative = if self.recgroup.contains(index) { 1i32 } else { 0i32 } as u32;
        let relative = index.index.wrapping_sub(is_relative * self.recgroup.first.index);
        (relative << 1) | is_relative
    }

    #[inline]
    pub unsafe fn add(&self, type_: CanonicalType) {
        // Add several pieces of information in a single number, for faster
        // hashing.
        let supertype_index = self.make_group_relative(type_.supertype);
        const { assert!(MAX_CANONICAL_TYPES <= (MAX_UINT32 >> 3) as usize) };
        let metadata = (supertype_index << 2) | ((*type_.is_shared.value_mut() as u32) << 1) | type_.is_final as u32;
        self.hasher.add(metadata);
        match type_.kind {
            CanonicalTypeKind::Function => {
                self.add_canonical_sig(type_.function_sig);
            }
            CanonicalTypeKind::Struct => {
                let descriptor_index = self.make_group_relative(type_.descriptor);
                let describes_index = self.make_group_relative(type_.describes);
                // {make_group_relative} returns a value at most 1 bit bigger than
                // the max canonical index, which currently fits into 20 bits. So
                // by shifting left by 11, we're not truncating anything. (And even
                // if we did, it's just a hash, collisions are OK.)
                let desc = (descriptor_index << 11) ^ describes_index;
                self.hasher.add(desc);
                self.add_canonical_struct_type(*type_.struct_type());
            }
            CanonicalTypeKind::Array => {
                self.add_canonical_array_type(*type_.array_type());
            }
            CanonicalTypeKind::Cont => {
                self.add_canonical_cont_type(**type_.cont_type());
            }
        }
    }

    #[inline]
    pub unsafe fn add_canonical_value_type(&self, value_type: CanonicalValueType) {
        if value_type.has_index() && self.recgroup.contains(value_type.ref_index()) {
            // For relative indexed types, add the relative index and the other bits
            // separately.
            // Shift the relative index by {MAX_CANONICAL_TYPES} to map it to a
            // different index space (note that collisions in hashing are OK
            // though).
            const { assert!(MAX_CANONICAL_TYPES <= (MAX_UINT32 / 2) as usize) };
            self.hasher.add(value_type.all_bits_without_index());
            self.hasher.add(
                value_type.ref_index().index.wrapping_sub(self.recgroup.first.index) as usize + MAX_CANONICAL_TYPES,
            );
        } else {
            self.hasher.add_2::<CanonicalValueType, _, _>(value_type);
        }
    }

    #[inline]
    pub unsafe fn add_canonical_sig(&self, sig: Ptr<CanonicalSig>) {
        self.hasher.add(sig.parameter_count());
        let range = sig.all();
        for type_ in rt::values(range.begin(), range.end()) {
            self.add_canonical_value_type(type_);
        }
    }

    #[inline]
    pub unsafe fn add_canonical_struct_type(&self, struct_type: Ptr<CanonicalStructType>) {
        self.hasher.add_range(struct_type.mutabilities());
        let range = struct_type.fields();
        for at_1 in rt::each(range.begin_2(), range.end_2()) {
            let field = at_1.cast::<ValueTypeBase>();
            self.add_canonical_value_type(CanonicalValueType { base: *field });
        }
    }

    #[inline]
    pub unsafe fn add_canonical_array_type(&self, array_type: Ptr<CanonicalArrayType>) {
        self.hasher.add(array_type.mutability());
        self.add_canonical_value_type(array_type.element_type());
    }

    #[inline]
    pub unsafe fn add_canonical_cont_type(&self, cont_type: CanonicalContType) {
        let cont_index = cont_type.contfun_typeindex();
        if self.recgroup.contains(cont_index) {
            self.hasher.add(cont_index.index.wrapping_sub(self.recgroup.first.index) as usize + MAX_CANONICAL_TYPES);
        } else {
            self.hasher.add(cont_index.index); // Not relative to this rec group
        }
    }

    #[inline]
    pub unsafe fn hash(self) -> usize {
        if V8_FLAGS.hashes_collide.to_value() {
            return COLLIDING_HASH as usize;
        }
        let h = self.hasher.hash();
        h
    }
}

/// Support for equality checking of recursion groups, where type indexes have
/// to be compared relative to their respective recursion group.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalEquality {
    /// Recursion group bounds for LHS and RHS.
    pub recgroup1: RecursionGroupRange,
    pub recgroup2: RecursionGroupRange,
}

impl CanonicalEquality {
    #[inline]
    pub unsafe fn new(recgroup1: RecursionGroupRange, recgroup2: RecursionGroupRange) -> Self {
        Self { recgroup1, recgroup2 }
    }

    #[inline]
    pub unsafe fn equal_type_index(self, index1: CanonicalTypeIndex, index2: CanonicalTypeIndex) -> bool {
        let relative_index = self.recgroup1.contains(index1);
        if relative_index != self.recgroup2.contains(index2) {
            return false;
        }
        if relative_index {
            // Compare relative type indexes within the respective recgroups.
            let rel_type1 = index1.index.wrapping_sub(self.recgroup1.first.index);
            let rel_type2 = index2.index.wrapping_sub(self.recgroup2.first.index);
            if rel_type1 != rel_type2 {
                return false;
            }
        } else if !index1.eq(index2) {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn equal_type(&self, type1: Ptr<CanonicalType>, type2: Ptr<CanonicalType>) -> bool {
        if !self.equal_type_index(type1.supertype, type2.supertype) {
            return false;
        }
        if type1.is_final != type2.is_final {
            return false;
        }
        if !eq(type1.is_shared, type2.is_shared) {
            return false;
        }
        match type1.kind {
            CanonicalTypeKind::Function => {
                matches!(type2.kind, CanonicalTypeKind::Function)
                    && self.equal_sig(type1.function_sig, type2.function_sig)
            }
            CanonicalTypeKind::Struct => {
                matches!(type2.kind, CanonicalTypeKind::Struct)
                    && self.equal_type_index(type1.descriptor, type2.descriptor)
                    && self.equal_type_index(type1.describes, type2.describes)
                    && self.equal_struct_type(*type1.struct_type(), *type2.struct_type())
            }
            CanonicalTypeKind::Array => {
                matches!(type2.kind, CanonicalTypeKind::Array)
                    && self.equal_array_type(**type1.array_type(), **type2.array_type())
            }
            CanonicalTypeKind::Cont => {
                matches!(type2.kind, CanonicalTypeKind::Cont)
                    && self.equal_cont_type(**type1.cont_type(), **type2.cont_type())
            }
        }
    }

    pub unsafe fn equal_type_plain(p0: *const Self, p1: *const CanonicalType, p2: *const CanonicalType) -> bool {
        (*p0).equal_type(Ptr::new(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn equal_types(&self, types1: Vector<CanonicalType>, types2: Vector<CanonicalType>) -> bool {
        equal_with_last2_and_pred(
            types1.begin(),
            types1.end(),
            types2.begin(),
            types2.end(),
            bind_front(
                Ptr::to(&mut rt::MemberFn::new(
                    Self::equal_type_plain
                        as unsafe fn(*const Self, *const CanonicalType, *const CanonicalType) -> bool,
                )),
                self.p(),
            ),
        )
    }

    #[inline]
    pub unsafe fn equal_value_type(self, type1: CanonicalValueType, type2: CanonicalValueType) -> bool {
        let indexed = type1.has_index();
        if indexed != type2.has_index() {
            return false;
        }
        if indexed {
            return type1.is_equal_except_index(type2) && self.equal_type_index(type1.ref_index(), type2.ref_index());
        }
        type1.eq(type2)
    }

    pub unsafe fn equal_value_type_by_pointer(p0: *const Self, p1: u32, p2: u32) -> bool {
        (*p0).equal_value_type(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn equal_sig(&self, sig1: Ptr<CanonicalSig>, sig2: Ptr<CanonicalSig>) -> bool {
        if sig1.parameter_count() != sig2.parameter_count() {
            return false;
        }
        equal_with_last2_and_pred(
            sig1.all().begin(),
            sig1.all().end(),
            sig2.all().begin(),
            sig2.all().end(),
            bind_front(
                Ptr::to(&mut rt::MemberFn::new(
                    Self::equal_value_type_by_pointer as unsafe fn(*const Self, u32, u32) -> bool,
                )),
                self.p(),
            ),
        )
    }

    #[inline]
    pub unsafe fn equal_struct_type(&self, type1: Ptr<CanonicalStructType>, type2: Ptr<CanonicalStructType>) -> bool {
        // Compare fields, including a check that the size is the same.
        // Compare mutabilities, skipping the check for the size.
        equal_with_last2_and_pred(
            type1.fields().begin_2(),
            type1.fields().end_2(),
            type2.fields().begin_2(),
            type2.fields().end_2(),
            bind_front(
                Ptr::to(&mut rt::MemberFn::new(
                    Self::equal_value_type_by_pointer as unsafe fn(*const Self, u32, u32) -> bool,
                )),
                self.p(),
            ),
        ) && equal_3(type1.mutabilities().begin_2(), type1.mutabilities().end_2(), type2.mutabilities().begin_2())
    }

    #[inline]
    pub unsafe fn equal_array_type(self, type1: CanonicalArrayType, type2: CanonicalArrayType) -> bool {
        type1.mutability() == type2.mutability() && self.equal_value_type(type1.element_type(), type2.element_type())
    }

    #[inline]
    pub unsafe fn equal_cont_type(self, type1: CanonicalContType, type2: CanonicalContType) -> bool {
        self.equal_type_index(type1.contfun_typeindex(), type2.contfun_typeindex())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalGroup {
    /// The storage of this vector is the TypeCanonicalizer's zone.
    pub types: Vector<CanonicalType>,
    pub first: CanonicalTypeIndex,
}

impl CanonicalGroup {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>, size: usize, first: CanonicalTypeIndex) -> Self {
        // size >= 2; otherwise a `CanonicalSingletonGroup` should have been used.
        rt::dcheck!(2 <= size);
        Self { types: zone.allocate_vector::<CanonicalType>(size), first }
    }

    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        let last = CanonicalTypeIndex {
            base: TypeIndex { index: self.first.index.wrapping_add(self.types.size().wrapping_sub(1) as u32) },
        };
        let other_last = CanonicalTypeIndex {
            base: TypeIndex { index: other.first.index.wrapping_add(other.types.size().wrapping_sub(1) as u32) },
        };
        let equality = CanonicalEquality::new(
            RecursionGroupRange { first: self.first, last },
            RecursionGroupRange { first: other.first, last: other_last },
        );
        equality.equal_types(self.types.to_vector(), other.types.to_vector())
    }

    #[inline]
    pub unsafe fn hash_value(&self) -> usize {
        let last = CanonicalTypeIndex {
            base: TypeIndex { index: self.first.index.wrapping_add(self.types.size() as u32).wrapping_sub(1) },
        };
        let hasher = CanonicalHashing::new(RecursionGroupRange { first: self.first, last });
        for t in rt::values(self.types.begin(), self.types.end()) {
            hasher.add(t);
        }
        hasher.hash()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalSingletonGroup {
    pub type_: CanonicalType,
    pub index: CanonicalTypeIndex,
}

impl CanonicalSingletonGroup {
    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        let equality = CanonicalEquality::new(
            RecursionGroupRange { first: self.index, last: self.index },
            RecursionGroupRange { first: other.index, last: other.index },
        );
        equality.equal_type(self.type_.p(), other.type_.p())
    }

    #[inline]
    pub unsafe fn hash_value(&self) -> usize {
        let hasher = CanonicalHashing::new(RecursionGroupRange { first: self.index, last: self.index });
        hasher.add(self.type_);
        hasher.hash()
    }
}

#[cfg(not(feature = "libv8.so"))]
/// Conceptually a vector of CanonicalType. Modification generally requires
/// synchronization, read-only access can be done without locking.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalTypeVector {
    pub segments: [AtomicPtr<Ptr<CanonicalTypeVectorSegment>>; CanonicalTypeVector::NUM_SEGMENTS as usize],
}
const _: () =
    assert!((CanonicalTypeVector::SEGMENT_SIZE * CanonicalTypeVector::NUM_SEGMENTS) as usize >= MAX_CANONICAL_TYPES);
const _: () = assert!(
    CanonicalTypeVector::NUM_SEGMENTS <= 1024,
    "Reconsider this data structure when increasing kMaxCanonicalTypes"
);

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalTypeVectorSegment {
    pub content: [AtomicPtr<Ptr<CanonicalType>>; CanonicalTypeVector::SEGMENT_SIZE as usize],
}

#[cfg(not(feature = "libv8.so"))]
impl CanonicalTypeVectorSegment {
    #[inline]
    // DCHECK_GT(SEGMENT_SIZE, index);
    pub unsafe fn index(&self, index: u32) -> Ptr<CanonicalType> {
        self.content.p().cast::<AtomicPtr<Ptr<CanonicalType>>>().offset(index as isize).load(MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set(&self, index: u32, type_: Ptr<CanonicalType>) {
        rt::dcheck!(CanonicalTypeVector::SEGMENT_SIZE > index);
        // DCHECK_NULL(content[index].load(std::memory_order_relaxed));
        self.content
            .p()
            .cast::<AtomicPtr<Ptr<CanonicalType>>>()
            .offset(index as isize)
            .store(type_, MEMORY_ORDER_RELAXED);
    }
}

impl CanonicalTypeVector {
    pub const SEGMENT_SIZE: u32 = 2048;

    pub const NUM_SEGMENTS: u32 =
        ((MAX_CANONICAL_TYPES + Self::SEGMENT_SIZE as usize - 1) / Self::SEGMENT_SIZE as usize) as u32;

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn index(&self, index: CanonicalTypeIndex) -> Ptr<CanonicalType> {
        let segment_idx = index.index / Self::SEGMENT_SIZE;
        // Only check against the static constant here; uninitialized segments are
        // {nullptr}, so accessing them crashes.
        let _cmp = Self::NUM_SEGMENTS > segment_idx;
        rt::check!(_cmp, v8_fatal, c"kNumSegments > segment_idx");
        let segment = self
            .segments
            .p()
            .cast::<AtomicPtr<Ptr<CanonicalTypeVectorSegment>>>()
            .offset(segment_idx as isize)
            .load(MEMORY_ORDER_RELAXED);
        let type_ = segment.index(index.index % Self::SEGMENT_SIZE);
        // DCHECK is sufficient as returning {nullptr} is safe.
        rt::dcheck!(!type_.is_null());
        type_
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reserve(&self, size: u32, zone: Ptr<Zone>) {
        rt::dcheck!(MAX_CANONICAL_TYPES >= size as usize);
        let mut segment_idx = size / Self::SEGMENT_SIZE;
        // Stop on the first segment (iterating backwards) which already exists.
        while self
            .segments
            .p()
            .cast::<AtomicPtr<Ptr<CanonicalTypeVectorSegment>>>()
            .offset(segment_idx as isize)
            .load(MEMORY_ORDER_RELAXED)
            .is_null()
        {
            self.segments
                .p()
                .cast::<AtomicPtr<Ptr<CanonicalTypeVectorSegment>>>()
                .offset(segment_idx as isize)
                .store(zone.make_canonical_type_vector_segment(), MEMORY_ORDER_RELAXED);
            let is = segment_idx == 0;
            segment_idx = segment_idx.wrapping_sub(1);
            if is {
                break;
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set(&self, index: CanonicalTypeIndex, type_: Ptr<CanonicalType>) {
        // No checking needed, this is only executed after CheckMaxCanonicalIndex.
        let segment_idx = index.index / Self::SEGMENT_SIZE;
        let segment = self
            .segments
            .p()
            .cast::<AtomicPtr<Ptr<CanonicalTypeVectorSegment>>>()
            .offset(segment_idx as isize)
            .load(MEMORY_ORDER_RELAXED);
        segment.set(index.index % Self::SEGMENT_SIZE, type_);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn clear_for_testing(&self) {
        for i in 0..Self::NUM_SEGMENTS {
            if self
                .segments
                .p()
                .cast::<AtomicPtr<Ptr<CanonicalTypeVectorSegment>>>()
                .offset(i as isize)
                .load(MEMORY_ORDER_RELAXED)
                .is_null()
            {
                break;
            }
            self.segments
                .p()
                .cast::<AtomicPtr<Ptr<CanonicalTypeVectorSegment>>>()
                .offset(i as isize)
                .store(Ptr::null(), MEMORY_ORDER_RELAXED);
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CanonicalTypeVectorSegment {
    #[inline]
    pub unsafe fn construct(&self) {
        rt::construct_array(
            self.content.p().cast::<AtomicPtr<Ptr<CanonicalType>>>(),
            rt::len(self.content.p()),
            |e_1| *e_1.m() = AtomicPtr::<Ptr<CanonicalType>>::new(),
        );
    }
}

impl TypeCanonicalizer {
    pub const PREDEFINED_ARRAY_I8_INDEX: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 0 } };
}

pub static PREDEFINED_ARRAY_I8_INDEX_STATIC: rt::Const<CanonicalTypeIndex> =
    rt::Const::new(TypeCanonicalizer::PREDEFINED_ARRAY_I8_INDEX);

impl TypeCanonicalizer {
    pub const PREDEFINED_ARRAY_I8_SHARED_INDEX: CanonicalTypeIndex =
        CanonicalTypeIndex { base: TypeIndex { index: 1 } };

    pub const PREDEFINED_ARRAY_I16_INDEX: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 2 } };
}

pub static PREDEFINED_ARRAY_I16_INDEX_STATIC: rt::Const<CanonicalTypeIndex> =
    rt::Const::new(TypeCanonicalizer::PREDEFINED_ARRAY_I16_INDEX);

impl TypeCanonicalizer {
    pub const PREDEFINED_ARRAY_I16_SHARED_INDEX: CanonicalTypeIndex =
        CanonicalTypeIndex { base: TypeIndex { index: 3 } };

    pub const PREDEFINED_ARRAY_EXTERN_REF_INDEX: CanonicalTypeIndex =
        CanonicalTypeIndex { base: TypeIndex { index: 4 } };

    pub const PREDEFINED_ARRAY_FUNC_REF_INDEX: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 5 } };

    /// Function signatures for compile-time builtins.
    /// Shorthands: "r" = nullable "externref", "e" = non-nullable "ref extern",
    /// "s" = "(ref shared null extern)", "t" = "(ref shared extern)".
    pub const PREDEFINED_SIG_INDEX_E_I: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 6 } };

    pub const PREDEFINED_SIG_INDEX_T_I: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 7 } };

    pub const PREDEFINED_SIG_INDEX_E_R: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 8 } };

    pub const PREDEFINED_SIG_INDEX_T_S: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 9 } };

    pub const PREDEFINED_SIG_INDEX_E_RR: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 10 } };

    pub const PREDEFINED_SIG_INDEX_T_SS: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 11 } };

    pub const PREDEFINED_SIG_INDEX_E_RII: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 12 } };

    pub const PREDEFINED_SIG_INDEX_T_SII: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 13 } };

    pub const PREDEFINED_SIG_INDEX_I_R: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 14 } };

    pub const PREDEFINED_SIG_INDEX_I_S: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 15 } };

    pub const PREDEFINED_SIG_INDEX_I_RI: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 16 } };

    pub const PREDEFINED_SIG_INDEX_I_SI: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 17 } };

    pub const PREDEFINED_SIG_INDEX_I_RR: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 18 } };

    pub const PREDEFINED_SIG_INDEX_I_SS: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 19 } };

    /// Shorthands: "a16" = nullable array of i16, "a8" analogous,
    /// "as16" = shared nullable array of i16, "as8" analogous,
    /// "n8" = non-nullable array of i8, "ns8" = non-nullable shared array of i8.
    pub const PREDEFINED_SIG_INDEX_E_A16II: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 20 } };

    pub const PREDEFINED_SIG_INDEX_T_AS16II: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 21 } };

    pub const PREDEFINED_SIG_INDEX_I_RA16I: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 22 } };

    pub const PREDEFINED_SIG_INDEX_I_SAS16I: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 23 } };

    pub const PREDEFINED_SIG_INDEX_I_RA8I: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 24 } };

    pub const PREDEFINED_SIG_INDEX_I_SAS8I: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 25 } };

    pub const PREDEFINED_SIG_INDEX_N8_R: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 26 } };

    pub const PREDEFINED_SIG_INDEX_NS8_S: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 27 } };

    pub const PREDEFINED_SIG_INDEX_E_A8II: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 28 } };

    pub const PREDEFINED_SIG_INDEX_T_AS8II: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: 29 } };

    pub const PREDEFINED_SIG_INDEX_CONFIGURE_ALL: CanonicalTypeIndex =
        CanonicalTypeIndex { base: TypeIndex { index: 30 } };

    pub const NUMBER_OF_PREDEFINED_TYPES: u32 = 31;

    /// TODO(manoskouk): Implement a fast version of this if we have evidence that
    /// it is needed.
    #[inline]
    pub unsafe fn get_subtyping_depth_slow(&self, index: CanonicalTypeIndex) -> u8 {
        let mut depth: u8 = 0;
        let mut type_ = self.canonical_types.index(index);
        while type_.supertype.valid() {
            type_ = self.canonical_types.index(type_.supertype);
            depth = depth.wrapping_add(1);
        }
        depth
    }
}

impl CanonicalType {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        *self.function_sig.p().cast::<CanonicalTypeUnion>().m() = *other.function_sig.p().cast::<CanonicalTypeUnion>();
        self.m().supertype = other.supertype;
        self.m().descriptor = other.descriptor;
        self.m().describes = other.describes;
        self.m().kind = other.kind;
        self.m().is_final = other.is_final;
        self.m().is_shared = other.is_shared;
        self.p()
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CanonicalTypeVector {
    #[inline]
    pub unsafe fn construct(&self) {
        rt::construct_array(
            self.segments.p().cast::<AtomicPtr<Ptr<CanonicalTypeVectorSegment>>>(),
            rt::len(self.segments.p()),
            |e_1| *e_1.m() = AtomicPtr::<Ptr<CanonicalTypeVectorSegment>>::new(),
        );
    }
}

pub unsafe fn get_type_canonicalizer() -> Ptr<TypeCanonicalizer> { get_wasm_engine().type_canonicalizer() }

impl TypeCanonicalizer {
    pub unsafe fn construct(&self) {
        self.m().canonical_supertypes = vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::new();
        self.m().canonical_groups = UnorderedSetCanonicalGroup::new();
        self.m().canonical_singleton_groups = UnorderedSetCanonicalSingletonGroup::new();
        self.canonical_types.construct();
        self.allocator.construct();
        self.zone.construct(self.allocator.p(), c"canonical type zone".p());
        self.mutex.construct();
        self.add_predefined_types();
    }

    pub unsafe fn add_recursive_group_wasm_module(&self, module: Ptr<WasmModule>, size: u32) {
        if size == 0 {
            return;
        }
        // If the caller knows statically that {size == 1}, it should have called
        // {add_recursive_singleton_group} directly. For cases where this is not
        // statically determined we add this dispatch here.
        if size == 1 {
            self.add_recursive_singleton_group(module);
            return;
        }
        let start_index = (module.types.size() as u32).wrapping_sub(size);
        // Multiple threads could try to register recursive groups concurrently.
        // TODO(manoskouk): Investigate if we can fine-grain the synchronization.
        let _mutex_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        // Compute the first canonical index in the recgroup in the case that it does
        // not already exist.
        if size as usize > MAX_CANONICAL_TYPES.wrapping_sub(self.canonical_supertypes.size()) {
            let oom_detail = FormattedString::<tuple_0>::new()
                .shl_i8_2::<13>(Ptr::new(rt::literal(b"Previously: \0")))
                .shl::<_, TupleI8ArrayUsize_15, ()>(self.canonical_supertypes.size())
                .shl_i8::<11, TupleI8ArrayI8Usize, __integer_sequence_2>(Ptr::new(rt::literal(b", adding: \0")))
                .shl::<_, TupleI8ArrayU32FormattedStringPart, ()>(size);
            V8::fatal_process_out_of_memory(
                Ptr::null(),
                c"too many canonicalized types".p(),
                Ptr::to(&mut OOMDetails {
                    is_heap_oom: false,
                    detail: Ptr::to(&mut oom_detail.print_to_array()).data_mut(),
                }),
            );
        }
        let first_new_canonical_index =
            CanonicalTypeIndex { base: TypeIndex { index: self.canonical_supertypes.size() as u32 } };
        // Create a snapshot of the zone; this will be restored in case we find a
        // matching recursion group.
        let zone_snapshot = self.zone.snapshot();
        // DCHECK_GE(module->types.size(), start_index + size);
        let mut group = CanonicalGroup::new(self.zone.p(), size as usize, first_new_canonical_index);
        let mut i: u32 = 0;
        while i < size {
            let mut t = self.canonicalize_type_def(
                module,
                ModuleTypeIndex { base: TypeIndex { index: start_index } },
                first_new_canonical_index,
                i,
            );
            group.types.index(i as usize).assign_move(t.p());
            i += 1;
        }
        let canonical_index = self.find_canonical_group(group.p());
        if canonical_index.valid() {
            // Delete zone memory from {canonicalize_type_def} and {CanonicalGroup}.
            zone_snapshot.restore(self.zone.p());
            // Identical group found. Map new types to the old types's canonical
            // representatives.
            let mut i: u32 = 0;
            while i < size {
                let existing_type_index =
                    CanonicalTypeIndex { base: TypeIndex { index: canonical_index.index.wrapping_add(i) } };
                *module.isorecursive_canonical_type_ids.index_mut(start_index.wrapping_add(i) as usize).m() =
                    existing_type_index;
                i += 1;
            }
            return;
        }
        self.canonical_supertypes.resize(first_new_canonical_index.index.wrapping_add(size) as usize);
        self.canonical_types.reserve(first_new_canonical_index.index.wrapping_add(size), self.zone.p());
        let mut i: u32 = 0;
        while i < size {
            let canonical_type = group.types.index(i as usize);
            let canonical_id =
                CanonicalTypeIndex { base: TypeIndex { index: first_new_canonical_index.index.wrapping_add(i) } };
            // {CanonicalGroup} allocates types in the Zone.
            // DCHECK(zone.Contains(&canonical_type));
            rt::dcheck!(
                !matches!(canonical_type.kind, CanonicalTypeKind::Function)
                    || canonical_type.function_sig.index().eq(canonical_id)
            );
            self.canonical_types.set(canonical_id, canonical_type);
            *self.canonical_supertypes.index_mut(canonical_id.index as usize).m() = canonical_type.supertype;
            *module.isorecursive_canonical_type_ids.index_mut(start_index.wrapping_add(i) as usize).m() = canonical_id;
            i += 1;
        }
        // Check that this canonical ID is not used yet.
        // DCHECK(std::none_of(canonical_singleton_groups.begin(), canonical_singleton_groups.end(), [=](auto& entry)
        //     { return entry.index == first_new_canonical_index; }));
        // DCHECK(std::none_of(canonical_groups.begin(), canonical_groups.end(), [=](auto& entry) { return
        //     entry.first == first_new_canonical_index; }));
        self.canonical_groups.emplace_ref(group.p());
    }

    pub unsafe fn add_recursive_singleton_group(&self, module: Ptr<WasmModule>) {
        // DCHECK(!module->types.empty());
        let type_index = module.types.size().wrapping_sub(1) as u32;
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.canonical_supertypes.size() == MAX_CANONICAL_TYPES {
            let oom_detail = FormattedString::<tuple_0>::new()
                .shl_i8_2::<13>(Ptr::new(rt::literal(b"Previously: \0")))
                .shl::<_, TupleI8ArrayUsize_15, ()>(self.canonical_supertypes.size())
                .shl_i8::<24, TupleI8ArrayI8Usize_2, __integer_sequence_2>(Ptr::new(rt::literal(
                    b", adding: 1 (singleton)\0",
                )));
            V8::fatal_process_out_of_memory(
                Ptr::null(),
                c"too many canonicalized types".p(),
                Ptr::to(&mut OOMDetails {
                    is_heap_oom: false,
                    detail: Ptr::to(&mut oom_detail.print_to_array()).data_mut(),
                }),
            );
        }
        let new_canonical_index =
            CanonicalTypeIndex { base: TypeIndex { index: self.canonical_supertypes.size() as u32 } };
        // Snapshot the zone before allocating the new type; the zone will be reset if
        // we find an identical type.
        let zone_snapshot = self.zone.snapshot();
        let type_ = self.canonicalize_type_def(
            module,
            ModuleTypeIndex { base: TypeIndex { index: type_index } },
            new_canonical_index,
            0,
        );
        let mut group = CanonicalSingletonGroup { type_, index: new_canonical_index };
        let index = self.find_canonical_group_canonical_singleton_group(group.p());
        if index.valid() {
            zone_snapshot.restore(self.zone.p());
            *module.isorecursive_canonical_type_ids.index_mut(type_index as usize).m() = index;
            return;
        }
        // Check that the new canonical ID is not used yet.
        // DCHECK(std::none_of(canonical_singleton_groups.begin(), canonical_singleton_groups.end(), [=](auto& entry)
        //     { return entry.index == new_canonical_index; }));
        // DCHECK(std::none_of(canonical_groups.begin(), canonical_groups.end(), [=](auto& entry) { return
        //     entry.first == new_canonical_index; }));
        // {group.type} is stack-allocated, whereas {canonical_singleton_groups}
        // creates a long-lived zone-allocated copy of it.
        let stored_group = self.canonical_singleton_groups.emplace_ref(group.p()).first;
        self.canonical_supertypes.push_back_copy(type_.supertype);
        self.canonical_types.reserve(new_canonical_index.index.wrapping_add(1), self.zone.p());
        // DCHECK_IMPLIES(stored_group->type.kind == CanonicalType::Function, stored_group->type.function_sig->index()
        //     == new_canonical_index);
        self.canonical_types.set(new_canonical_index, stored_group.type_.p());
        *module.isorecursive_canonical_type_ids.index_mut(type_index as usize).m() = new_canonical_index;
    }

    pub unsafe fn add_recursive_group(&self, sig: Ptr<FunctionSig>) -> CanonicalTypeIndex {
        let final_ = true;
        // Because of the checks above, we can treat the type_def as canonical.
        // TODO(366180605): It would be nice to not have to rely on a cast here.
        // Is there a way to avoid it? In the meantime, these asserts provide at
        // least partial assurances that the cast is safe:
        const { assert!(size_of::<CanonicalValueType>() == size_of::<ValueType>()) };
        let mut canonical = CanonicalType::new(
            sig.cast(),
            CanonicalTypeIndex { base: NO_SUPER_TYPE.base },
            final_,
            SharedFlag::new(false),
        );
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.canonical_supertypes.size() == MAX_CANONICAL_TYPES {
            let oom_detail = FormattedString::<tuple_0>::new()
                .shl_i8_2::<13>(Ptr::new(rt::literal(b"Previously: \0")))
                .shl::<_, TupleI8ArrayUsize_15, ()>(self.canonical_supertypes.size())
                .shl_i8::<26, TupleI8ArrayI8Usize_3, __integer_sequence_2>(Ptr::new(rt::literal(
                    b", adding: 1 (functionsig)\0",
                )));
            V8::fatal_process_out_of_memory(
                Ptr::null(),
                c"too many canonicalized types".p(),
                Ptr::to(&mut OOMDetails {
                    is_heap_oom: false,
                    detail: Ptr::to(&mut oom_detail.print_to_array()).data_mut(),
                }),
            );
        }
        // Fast path lookup before canonicalizing (== copying into the
        // TypeCanonicalizer's zone) the function signature.
        let new_canonical_index =
            CanonicalTypeIndex { base: TypeIndex { index: self.canonical_supertypes.size() as u32 } };
        let index = self.find_canonical_group_canonical_singleton_group(Ptr::to(&mut CanonicalSingletonGroup {
            type_: canonical,
            index: new_canonical_index,
        }));
        if index.valid() {
            return index;
        }
        // Copy into this class's zone to store this as a new canonical function type.
        let builder = CanonicalSigBuilder::new(self.zone.p(), sig.return_count(), sig.parameter_count());
        let range = sig.returns();
        for ret_ in rt::values(range.begin(), range.end()) {
            builder.add_return(CanonicalValueType { base: ret_.base });
        }
        let range_2 = sig.parameters();
        for param in rt::values(range_2.begin(), range_2.end()) {
            builder.add_param(CanonicalValueType { base: param.base });
        }
        canonical.function_sig = builder.get(new_canonical_index);
        let mut group = CanonicalSingletonGroup { type_: canonical, index: new_canonical_index };
        // Copying the signature shouldn't make a difference: There is no match.
        rt::dcheck!(!self.find_canonical_group_canonical_singleton_group(group.p()).base.valid());
        // Check that the new canonical ID is not used yet.
        // DCHECK(std::none_of(canonical_singleton_groups.begin(), canonical_singleton_groups.end(), [=](auto& entry)
        //     { return entry.index == new_canonical_index; }));
        // DCHECK(std::none_of(canonical_groups.begin(), canonical_groups.end(), [=](auto& entry) { return
        //     entry.first == new_canonical_index; }));
        // {group.type} is stack-allocated, whereas {canonical_singleton_groups}
        // creates a long-lived zone-allocated copy of it.
        let stored_group = self.canonical_singleton_groups.emplace_ref(group.p()).first.deref();
        self.canonical_supertypes.push_back_move(CanonicalTypeIndex { base: NO_SUPER_TYPE.base });
        self.canonical_types.reserve(new_canonical_index.index.wrapping_add(1), self.zone.p());
        rt::dcheck!(canonical.function_sig.index().eq(new_canonical_index));
        self.canonical_types.set(new_canonical_index, stored_group.type_.p());
        new_canonical_index
    }

    pub unsafe fn lookup_function_signature(&self, index: CanonicalTypeIndex) -> Ptr<CanonicalSig> {
        let type_ = self.canonical_types.index(index);
        let _cmp = matches!(type_.kind, CanonicalTypeKind::Function);
        rt::check!(_cmp, v8_fatal, c"type->kind == CanonicalType::kFunction");
        rt::dcheck!(index.eq(type_.function_sig.index()));
        type_.function_sig
    }

    pub unsafe fn lookup_struct(&self, index: CanonicalTypeIndex) -> Ptr<CanonicalStructType> {
        let type_ = self.canonical_types.index(index);
        let _cmp = matches!(type_.kind, CanonicalTypeKind::Struct);
        rt::check!(_cmp, v8_fatal, c"type->kind == CanonicalType::kStruct");
        *type_.struct_type()
    }

    pub unsafe fn lookup_array(&self, index: CanonicalTypeIndex) -> Ptr<CanonicalArrayType> {
        let type_ = self.canonical_types.index(index);
        let _cmp = matches!(type_.kind, CanonicalTypeKind::Array);
        rt::check!(_cmp, v8_fatal, c"type->kind == CanonicalType::kArray");
        *type_.array_type()
    }

    pub unsafe fn add_predefined_singleton_group(&self, index: CanonicalTypeIndex, type_: Ptr<CanonicalType>) {
        let mut group = CanonicalSingletonGroup { type_: *type_, index };
        let stored_group = self.canonical_singleton_groups.emplace_ref(group.p()).first.deref();
        self.canonical_types.set(index, stored_group.type_.p());
        self.canonical_supertypes
            .emplace_back_with_arg::<CanonicalTypeIndex, _>(CanonicalTypeIndex { base: NO_SUPER_TYPE.base });
        // DCHECK_LE(canonical_supertypes.size(), MAX_CANONICAL_TYPES);
    }

    pub unsafe fn add_predefined_types(&self) {
        // Array types.
        self.canonical_types.reserve(Self::NUMBER_OF_PREDEFINED_TYPES, self.zone.p());
        for at_1 in rt::each_in(PREDEFINED_ARRAY_TYPES.p()) {
            let (index, element_type, sharedness) = at_1.parts();
            rt::dcheck!(Self::NUMBER_OF_PREDEFINED_TYPES > index.index);
            // DCHECK_EQ(index.index, canonical_singleton_groups.size());
            let type_ = self.zone.make(CanonicalArrayType::new(element_type, ADD_PREDEFINED_TYPES_MUTABLE, sharedness));
            self.add_predefined_singleton_group(
                index,
                Ptr::to(&mut CanonicalType::with_type(type_, NO_SUPER, ADD_PREDEFINED_TYPES_FINAL, sharedness)),
            );
        }
        // Signature types.
        for at_2 in rt::each_in(PREDEFINED_SIGS.p()) {
            let (index, return_count, parameter_count, reps) = at_2.parts();
            rt::dcheck!(Self::NUMBER_OF_PREDEFINED_TYPES > index.index);
            // DCHECK_EQ(index.index, canonical_singleton_groups.size());
            let type_ = self.zone.make_canonical_sig(return_count, parameter_count, reps, index);
            self.add_predefined_singleton_group(
                index,
                Ptr::to(&mut CanonicalType::new(type_, NO_SUPER, ADD_PREDEFINED_TYPES_FINAL, SharedFlag::new(false))),
            );
        }
    }
}

pub const ADD_PREDEFINED_TYPES_FINAL: bool = true;

pub const NO_SUPER: CanonicalTypeIndex = CanonicalTypeIndex { base: TypeIndex { index: u32::MAX } };

/// Array types.
pub static PREDEFINED_ARRAY_TYPES: rt::Const<[tuple<CanonicalTypeIndex, CanonicalValueType, SharedFlag>; 6]> =
    rt::Const::new([
        tuple::<CanonicalTypeIndex, CanonicalValueType, SharedFlag> {
            __base: __tuple_impl_3::<CanonicalTypeIndex, CanonicalValueType, SharedFlag> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 0 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, CanonicalValueType> {
                    __value: CanonicalValueType { base: ValueTypeBase { bit_field: 14368 } },
                },
                base___tuple_leaf__: __tuple_leaf::<2, SharedFlag> {
                    __value: SharedFlag { value: false, _of: PhantomData },
                },
            },
        },
        tuple::<CanonicalTypeIndex, CanonicalValueType, SharedFlag> {
            __base: __tuple_impl_3::<CanonicalTypeIndex, CanonicalValueType, SharedFlag> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 1 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, CanonicalValueType> {
                    __value: CanonicalValueType { base: ValueTypeBase { bit_field: 14368 } },
                },
                base___tuple_leaf__: __tuple_leaf::<2, SharedFlag> {
                    __value: SharedFlag { value: true, _of: PhantomData },
                },
            },
        },
        tuple::<CanonicalTypeIndex, CanonicalValueType, SharedFlag> {
            __base: __tuple_impl_3::<CanonicalTypeIndex, CanonicalValueType, SharedFlag> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 2 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, CanonicalValueType> {
                    __value: CanonicalValueType { base: ValueTypeBase { bit_field: 14880 } },
                },
                base___tuple_leaf__: __tuple_leaf::<2, SharedFlag> {
                    __value: SharedFlag { value: false, _of: PhantomData },
                },
            },
        },
        tuple::<CanonicalTypeIndex, CanonicalValueType, SharedFlag> {
            __base: __tuple_impl_3::<CanonicalTypeIndex, CanonicalValueType, SharedFlag> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 3 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, CanonicalValueType> {
                    __value: CanonicalValueType { base: ValueTypeBase { bit_field: 14880 } },
                },
                base___tuple_leaf__: __tuple_leaf::<2, SharedFlag> {
                    __value: SharedFlag { value: true, _of: PhantomData },
                },
            },
        },
        tuple::<CanonicalTypeIndex, CanonicalValueType, SharedFlag> {
            __base: __tuple_impl_3::<CanonicalTypeIndex, CanonicalValueType, SharedFlag> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 4 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, CanonicalValueType> {
                    __value: CanonicalValueType { base: ValueTypeBase { bit_field: 6149 } },
                },
                base___tuple_leaf__: __tuple_leaf::<2, SharedFlag> {
                    __value: SharedFlag { value: false, _of: PhantomData },
                },
            },
        },
        tuple::<CanonicalTypeIndex, CanonicalValueType, SharedFlag> {
            __base: __tuple_impl_3::<CanonicalTypeIndex, CanonicalValueType, SharedFlag> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 5 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, CanonicalValueType> {
                    __value: CanonicalValueType { base: ValueTypeBase { bit_field: 5189 } },
                },
                base___tuple_leaf__: __tuple_leaf::<2, SharedFlag> {
                    __value: SharedFlag { value: false, _of: PhantomData },
                },
            },
        },
    ]);

pub const ADD_PREDEFINED_TYPES_MUTABLE: bool = true;

/// Signature types.
pub const REF_EXTERN: CanonicalValueType = CanonicalValueType { base: ValueTypeBase { bit_field: 6145 } };

pub const SHARED_REF_EXTERN: CanonicalValueType = CanonicalValueType { base: ValueTypeBase { bit_field: 6177 } };

pub const EXTERN_REF: CanonicalValueType = CanonicalValueType { base: ValueTypeBase { bit_field: 6149 } };

pub const SHARED_EXTERN_REF: CanonicalValueType = CanonicalValueType { base: ValueTypeBase { bit_field: 6181 } };

pub const ADD_PREDEFINED_TYPES_I32: CanonicalValueType =
    CanonicalValueType { base: ValueTypeBase { bit_field: 11808 } };

pub const ADD_PREDEFINED_TYPES_A8: CanonicalValueType = CanonicalValueType { base: ValueTypeBase { bit_field: 199 } };

pub const ADD_PREDEFINED_TYPES_AS8: CanonicalValueType = CanonicalValueType { base: ValueTypeBase { bit_field: 743 } };

pub const ADD_PREDEFINED_TYPES_A16: CanonicalValueType = CanonicalValueType { base: ValueTypeBase { bit_field: 1223 } };

pub const ADD_PREDEFINED_TYPES_AS16: CanonicalValueType =
    CanonicalValueType { base: ValueTypeBase { bit_field: 1767 } };

pub const ADD_PREDEFINED_TYPES_N8: CanonicalValueType = CanonicalValueType { base: ValueTypeBase { bit_field: 195 } };

pub const ADD_PREDEFINED_TYPES_NS8: CanonicalValueType = CanonicalValueType { base: ValueTypeBase { bit_field: 739 } };

pub const ADD_PREDEFINED_TYPES_AE: CanonicalValueType = CanonicalValueType { base: ValueTypeBase { bit_field: 2247 } };

pub const ADD_PREDEFINED_TYPES_AF: CanonicalValueType = CanonicalValueType { base: ValueTypeBase { bit_field: 2759 } };

pub static REPS_E_I: rt::Const<[CanonicalValueType; 2]> = rt::Const::new([REF_EXTERN, ADD_PREDEFINED_TYPES_I32]);

pub static REPS_T_I: rt::Const<[CanonicalValueType; 2]> = rt::Const::new([SHARED_REF_EXTERN, ADD_PREDEFINED_TYPES_I32]);

pub static REPS_E_RR: rt::Const<[CanonicalValueType; 3]> = rt::Const::new([REF_EXTERN, EXTERN_REF, EXTERN_REF]);

pub static REPS_T_SS: rt::Const<[CanonicalValueType; 3]> =
    rt::Const::new([SHARED_REF_EXTERN, SHARED_EXTERN_REF, SHARED_EXTERN_REF]);

pub static REPS_E_RII: rt::Const<[CanonicalValueType; 4]> =
    rt::Const::new([REF_EXTERN, EXTERN_REF, ADD_PREDEFINED_TYPES_I32, ADD_PREDEFINED_TYPES_I32]);

pub static REPS_T_SII: rt::Const<[CanonicalValueType; 4]> =
    rt::Const::new([SHARED_REF_EXTERN, SHARED_EXTERN_REF, ADD_PREDEFINED_TYPES_I32, ADD_PREDEFINED_TYPES_I32]);

pub static REPS_I_RI: rt::Const<[CanonicalValueType; 3]> =
    rt::Const::new([ADD_PREDEFINED_TYPES_I32, EXTERN_REF, ADD_PREDEFINED_TYPES_I32]);

pub static REPS_I_SI: rt::Const<[CanonicalValueType; 3]> =
    rt::Const::new([ADD_PREDEFINED_TYPES_I32, SHARED_EXTERN_REF, ADD_PREDEFINED_TYPES_I32]);

pub static REPS_I_RR: rt::Const<[CanonicalValueType; 3]> =
    rt::Const::new([ADD_PREDEFINED_TYPES_I32, EXTERN_REF, EXTERN_REF]);

pub static REPS_I_SS: rt::Const<[CanonicalValueType; 3]> =
    rt::Const::new([ADD_PREDEFINED_TYPES_I32, SHARED_EXTERN_REF, SHARED_EXTERN_REF]);

pub static REPS_E_A16II: rt::Const<[CanonicalValueType; 4]> =
    rt::Const::new([REF_EXTERN, ADD_PREDEFINED_TYPES_A16, ADD_PREDEFINED_TYPES_I32, ADD_PREDEFINED_TYPES_I32]);

pub static REPS_T_AS16II: rt::Const<[CanonicalValueType; 4]> =
    rt::Const::new([SHARED_REF_EXTERN, ADD_PREDEFINED_TYPES_AS16, ADD_PREDEFINED_TYPES_I32, ADD_PREDEFINED_TYPES_I32]);

pub static REPS_I_RA16I: rt::Const<[CanonicalValueType; 4]> =
    rt::Const::new([ADD_PREDEFINED_TYPES_I32, EXTERN_REF, ADD_PREDEFINED_TYPES_A16, ADD_PREDEFINED_TYPES_I32]);

pub static REPS_I_SAS16I: rt::Const<[CanonicalValueType; 4]> =
    rt::Const::new([ADD_PREDEFINED_TYPES_I32, SHARED_EXTERN_REF, ADD_PREDEFINED_TYPES_AS16, ADD_PREDEFINED_TYPES_I32]);

pub static REPS_I_RA8I: rt::Const<[CanonicalValueType; 4]> =
    rt::Const::new([ADD_PREDEFINED_TYPES_I32, EXTERN_REF, ADD_PREDEFINED_TYPES_A8, ADD_PREDEFINED_TYPES_I32]);

pub static REPS_I_SAS8I: rt::Const<[CanonicalValueType; 4]> =
    rt::Const::new([ADD_PREDEFINED_TYPES_I32, SHARED_EXTERN_REF, ADD_PREDEFINED_TYPES_AS8, ADD_PREDEFINED_TYPES_I32]);

pub static REPS_N8_R: rt::Const<[CanonicalValueType; 2]> = rt::Const::new([ADD_PREDEFINED_TYPES_N8, EXTERN_REF]);

pub static REPS_NS8_S: rt::Const<[CanonicalValueType; 2]> =
    rt::Const::new([ADD_PREDEFINED_TYPES_NS8, SHARED_EXTERN_REF]);

pub static REPS_E_A8II: rt::Const<[CanonicalValueType; 4]> =
    rt::Const::new([REF_EXTERN, ADD_PREDEFINED_TYPES_A8, ADD_PREDEFINED_TYPES_I32, ADD_PREDEFINED_TYPES_I32]);

pub static REPS_T_AS8II: rt::Const<[CanonicalValueType; 4]> =
    rt::Const::new([SHARED_REF_EXTERN, ADD_PREDEFINED_TYPES_AS8, ADD_PREDEFINED_TYPES_I32, ADD_PREDEFINED_TYPES_I32]);

pub static REPS_CONFIGURE_ALL: rt::Const<[CanonicalValueType; 4]> =
    rt::Const::new([ADD_PREDEFINED_TYPES_AE, ADD_PREDEFINED_TYPES_AF, ADD_PREDEFINED_TYPES_A8, EXTERN_REF]);

pub static PREDEFINED_SIGS: rt::Const<[tuple_4<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>>; 25]> =
    rt::Const::new([
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 6 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 1 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_E_I.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 7 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 1 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_T_I.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 8 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 1 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_E_RR.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 9 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 1 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_T_SS.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 10 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 2 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_E_RR.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 11 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 2 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_T_SS.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 12 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 3 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_E_RII.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 13 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 3 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_T_SII.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 14 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 1 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_I_RI.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 15 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 1 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_I_SI.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 16 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 2 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_I_RI.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 17 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 2 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_I_SI.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 18 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 2 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_I_RR.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 19 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 2 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_I_SS.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 20 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 3 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_E_A16II.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 21 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 3 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_T_AS16II.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 22 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 3 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_I_RA16I.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 23 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 3 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_I_SAS16I.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 24 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 3 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_I_RA8I.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 25 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 3 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_I_SAS8I.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 26 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 1 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_N8_R.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 27 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 1 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_NS8_S.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 28 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 3 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_E_A8II.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 29 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 3 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> { __value: REPS_T_AS8II.p().cast() },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, Ptr<CanonicalValueType>> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 30 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 0 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 4 },
                base___tuple_leaf___: __tuple_leaf::<3, Ptr<CanonicalValueType>> {
                    __value: REPS_CONFIGURE_ALL.p().cast(),
                },
            },
        },
    ]);

impl TypeCanonicalizer {
    /// Returns if {sub_index} is a canonical subtype of {super_type}, which must
    /// be an indexed type. Interprets {sub_index} as (exact sub_index), which is
    /// appropriate for checking the actual type of a thing against a required
    /// type.
    pub unsafe fn is_canonical_subtype(&self, sub_index: CanonicalTypeIndex, super_type: CanonicalValueType) -> bool {
        rt::dcheck!(super_type.base.has_index());
        // Fast path without synchronization:
        if sub_index.eq(super_type.ref_index()) {
            return true;
        }
        // If the supertype is exact, then only the equality case above is
        // successful.
        if super_type.is_exact() {
            return false;
        }
        // Multiple threads could try to register and access recursive groups
        // concurrently.
        // TODO(manoskouk): Investigate if we can improve this synchronization.
        let _mutex_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.is_canonical_subtype_locked(sub_index, super_type.ref_index())
    }

    pub unsafe fn is_canonical_subtype_locked(
        &self,
        mut sub_index: CanonicalTypeIndex,
        super_index: CanonicalTypeIndex,
    ) -> bool {
        while sub_index.valid() {
            if sub_index.eq(super_index) {
                return true;
            }
            // TODO(jkummerow): Investigate if replacing this with
            // `sub_index = canonical_types[sub_index].supertype;`
            // has acceptable performance, which would allow us to save the memory
            // cost of storing {canonical_supertypes}.
            sub_index = *self.canonical_supertypes.index(sub_index.index as usize);
        }
        false
    }

    pub unsafe fn is_heap_subtype(&self, sub: CanonicalTypeIndex, super_: CanonicalTypeIndex) -> bool {
        rt::dcheck!(!sub.eq(super_));
        let _mutex_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.is_canonical_subtype_locked(sub, super_)
    }

    pub unsafe fn empty_storage_for_testing(&self) {
        // Any remaining native modules might reference the types we're about to
        // clear.
        check_eq_3!(get_wasm_engine().native_module_count(), 0, c"GetWasmEngine()->NativeModuleCount() == 0");
        let _mutex_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.canonical_types.clear_for_testing();
        self.canonical_supertypes.clear();
        self.canonical_groups.clear();
        self.canonical_singleton_groups.clear();
        self.zone.reset();
        self.add_predefined_types();
    }

    /// Canonicalize the module-specific type at `recgroup_start +
    /// offset_in_recgroup` within the recursion group starting at
    /// `recgroup_start`, using `canonical_recgroup_start` as the start offset of
    /// types within the recursion group.
    pub unsafe fn canonicalize_type_def(
        &self,
        module: Ptr<WasmModule>,
        recgroup_start: ModuleTypeIndex,
        canonical_recgroup_start: CanonicalTypeIndex,
        offset_in_recgroup: u32,
    ) -> CanonicalType {
        let canonicalize_type_index = move |type_index: ModuleTypeIndex| -> CanonicalTypeIndex {
            if !type_index.valid() {
                return CanonicalTypeIndex::invalid();
            }
            if lt_strong_ordering_2(type_index.cmp(recgroup_start), CmpUnspecifiedParam { _empty: 0 }) {
                // This references a type from an earlier recgroup; use the
                // already-canonicalized type index.
                return module.canonical_type_id(type_index);
            }
            // For types within the same recgroup, generate indexes assuming that this
            // is a new canonical recgroup. To prevent truncation in the
            // CanonicalValueType's bit field, we must check the range here.
            let new_index =
                canonical_recgroup_start.index.wrapping_add(type_index.index.wrapping_sub(recgroup_start.index));
            if new_index as usize >= MAX_CANONICAL_TYPES {
                V8::fatal_process_out_of_memory(Ptr::null(), c"too many canonicalized types".p(), NO_OOM_DETAILS.p());
            }
            CanonicalTypeIndex { base: TypeIndex { index: new_index } }
        };
        let canonicalize_value_type = move |type_: ValueType| -> CanonicalValueType {
            if !type_.has_index() {
                return CanonicalValueType { base: type_.base };
            }
            const { assert!(MAX_CANONICAL_TYPES <= (1i32 << ValueTypeBase::NUM_INDEX_BITS) as usize) };
            type_.canonicalize(canonicalize_type_index(type_.ref_index()))
        };
        let module_type_index =
            ModuleTypeIndex { base: TypeIndex { index: recgroup_start.index.wrapping_add(offset_in_recgroup) } };
        let type_ = *module.type_(module_type_index);
        let supertype: CanonicalTypeIndex = canonicalize_type_index(type_.supertype);
        match type_.kind {
            TypeDefinition::FUNCTION => {
                let original_sig = type_.function_sig;
                let builder = CanonicalSigBuilder::new(
                    self.zone.p(),
                    original_sig.return_count(),
                    original_sig.parameter_count(),
                );
                let range = original_sig.returns();
                for ret_ in rt::values(range.begin(), range.end()) {
                    builder.add_return(canonicalize_value_type(ret_));
                }
                let range_2 = original_sig.parameters();
                for param in rt::values(range_2.begin(), range_2.end()) {
                    builder.add_param(canonicalize_value_type(param));
                }
                let index = CanonicalTypeIndex {
                    base: TypeIndex { index: canonical_recgroup_start.index.wrapping_add(offset_in_recgroup) },
                };
                return CanonicalType::new(builder.get(index), supertype, type_.is_final, type_.is_shared);
            }
            TypeDefinition::STRUCT => {
                let original_type = *type_.struct_type();
                let builder = BuilderImpl::<CanonicalStructType, CanonicalValueType, Zone>::new(
                    self.zone.p(),
                    original_type.field_count(),
                    original_type.is_descriptor(),
                    original_type.is_shared(),
                );
                let mut i: u32 = 0;
                while i < original_type.field_count() {
                    builder.add_field(
                        canonicalize_value_type(original_type.field(i)),
                        original_type.mutability(i),
                        original_type.field_offset(i),
                    );
                    i += 1;
                }
                builder.set_total_fields_size(original_type.total_fields_size());
                return CanonicalType::with_type_canonical_struct_type(
                    builder.build(ComputeOffsets::UseProvidedOffsets),
                    supertype,
                    canonicalize_type_index(type_.descriptor),
                    canonicalize_type_index(type_.describes),
                    type_.is_final,
                    type_.is_shared,
                );
            }
            TypeDefinition::ARRAY => {
                // DCHECK_EQ(type.array_type->is_shared(), type.is_shared);
                let element_type: CanonicalValueType = canonicalize_value_type((*type_.array_type()).element_type());
                let array_type = self.zone.make(CanonicalArrayType::new(
                    element_type,
                    (*type_.array_type()).mutability(),
                    type_.is_shared,
                ));
                return CanonicalType::with_type(array_type, supertype, type_.is_final, type_.is_shared);
            }
            TypeDefinition::CONT => {
                let canonical_index: CanonicalTypeIndex =
                    canonicalize_type_index((*type_.cont_type()).contfun_typeindex());
                let canonical_cont = self.zone.make(CanonicalContType::new(canonical_index));
                return CanonicalType::with_type_canonical_cont_type(
                    canonical_cont,
                    supertype,
                    type_.is_final,
                    type_.is_shared,
                );
            }
            _ => {}
        }
        unreachable!()
    }

    /// Returns the index of the canonical representative of the first type in this
    /// group if it exists, and `CanonicalTypeIndex::invalid()` otherwise.
    pub unsafe fn find_canonical_group(&self, group: Ptr<CanonicalGroup>) -> CanonicalTypeIndex {
        // Groups of size 0 do not make sense here; groups of size 1 should use
        // {CanonicalSingletonGroup} (see below).
        // DCHECK_LT(1, group.types.size());
        let it = self.canonical_groups.find(group);
        if eq_hash_const_iterator(it, self.canonical_groups.end()) { CanonicalTypeIndex::invalid() } else { it.first }
    }

    /// Returns the canonical index of the given group if it already exists.
    pub unsafe fn find_canonical_group_canonical_singleton_group(
        &self,
        group: Ptr<CanonicalSingletonGroup>,
    ) -> CanonicalTypeIndex {
        let it = self.canonical_singleton_groups.find(group);
        const { assert!(MAX_CANONICAL_TYPES <= MAX_INT as usize) };
        if eq_hash_const_iterator(it, self.canonical_singleton_groups.end()) {
            CanonicalTypeIndex::invalid()
        } else {
            it.index
        }
    }

    pub unsafe fn estimate_current_memory_consumption(&self) -> usize {
        // The storage of the canonical group's types is accounted for via the
        // allocator below (which tracks the zone memory).
        let _mutex_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let mut result = content_size(self.canonical_supertypes.p());
        result = result.wrapping_add(content_size_unordered_set(self.canonical_groups.p()));
        result = result.wrapping_add(content_size_unordered_set(self.canonical_singleton_groups.p()));
        // Note: the allocator also tracks zone allocations of `canonical_types`.
        result = result.wrapping_add(self.allocator.get_current_memory_usage());
        if V8_FLAGS.trace_wasm_offheap_memory.to_value() {
            printf(c"TypeCanonicalizer: %zu\n".p(), rt::va!(result));
        }
        result
    }

    pub unsafe fn get_current_number_of_types(&self) -> usize {
        let _mutex_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.canonical_supertypes.size()
    }
}

pub unsafe fn maybe_grow_rtts(
    isolate: Ptr<Isolate>,
    mut old_rtts_raw: Tagged<WeakFixedArray>,
    id: CanonicalTypeIndex,
    allocation: AllocationType,
) -> MaybeDirectHandle<WeakFixedArray> {
    // The fast path is non-handlified.

    // This invocation's {id} may be the next invocation's {old_length}, and
    // the {old_length * 3} computation below must not overflow.
    const { assert!(MAX_CANONICAL_TYPES <= (MAX_INT / 3 - 1) as usize) };
    // Canonical types are zero-indexed.
    let length = id.index.wrapping_add(1);
    // Fast path: length is sufficient.
    let old_length = *Ptr::to(&mut old_rtts_raw.ulength()).value_move();
    if old_length >= length {
        return MaybeDirectHandle::new();
    }
    // Allocate a bigger WeakFixedArray, growing exponentially.
    let new_length = (old_length.wrapping_mul(3) / 2).max(length);
    check_lt!(old_length, new_length, c"old_length < new_length");
    // Allocation can invalidate previous unhandled pointers.
    let old_rtts = <DirectHandle<WeakFixedArray>>::with_object(old_rtts_raw, isolate);
    old_rtts_raw = <Tagged<WeakFixedArray>>::new();
    // We allocate the WeakFixedArray filled with undefined values, as we cannot
    // pass the cleared value in a handle (see https://crbug.com/364591622). We
    // overwrite the new entries via {memset_tagged} afterwards.
    let new_rtts = <DirectHandle<WeakFixedArray>>::from_handle(WeakFixedArray::make_isolate(
        isolate,
        new_length,
        allocation,
        MaybeDirectHandle::new(),
    ));
    <TaggedArrayBase<WeakFixedArray, MaybeObject>>::copy_elements(
        isolate,
        new_rtts.deref(),
        0,
        old_rtts.deref(),
        0,
        old_length,
        DEFAULT_MODE,
    );
    memset_tagged_slot_base(
        new_rtts.raw_field_of_first_element_2().add(old_length).base,
        TaggedUnion::from_tagged_cleared_weak_value(cleared_value()),
        new_length.wrapping_sub(old_length) as usize,
    );
    MaybeDirectHandle::from_direct_handle(new_rtts)
}

impl TypeCanonicalizer {
    pub unsafe fn prepare_for_canonical_type_id(isolate: Ptr<Isolate>, id: CanonicalTypeIndex, shared: SharedFlag) {
        let mut new_rtts = <DirectHandle<WeakFixedArray>>::new();
        if maybe_grow_rtts(isolate, isolate.heap_mut().wasm_canonical_rtts(), id, AllocationType::Old)
            .to_handle(new_rtts.p())
        {
            isolate.heap_mut().set_wasm_canonical_rtts_2(new_rtts.deref());
        }
        if *shared.to_ref() {
            // Another thread may cause shared GC while holding this mutex. We have to
            // use a safepoint-aware MutexGuard here, otherwise the GC might wait
            // forever on this blocked thread.
            rt::object!(
                mutex_guard = ParkedMutexGuard::construct(
                    isolate.main_thread_local_isolate(),
                    isolate.shared_space_isolate().wasm_shared_canonical_types_mutex()
                )
            );
            let mut new_shared_rtts = <DirectHandle<WeakFixedArray>>::new();
            if maybe_grow_rtts(
                isolate,
                isolate.shared_space_isolate().heap_mut().wasm_shared_canonical_rtts(),
                id,
                AllocationType::SharedOld,
            )
            .to_handle(new_shared_rtts.p())
            {
                isolate.shared_space_isolate().heap_mut().set_wasm_shared_canonical_rtts_2(new_shared_rtts.deref());
            }
        }
    }

    pub unsafe fn clear_wasm_canonical_types_for_testing(isolate: Ptr<Isolate>) {
        let roots = ReadOnlyRoots::from_isolate(isolate);
        isolate.heap_mut().set_wasm_canonical_rtts_2(Tagged::from_tagged_read_only(roots.empty_weak_fixed_array()));
        isolate.heap_mut().set_js_to_wasm_wrappers_2(isolate.heap_mut().empty_protected_weak_fixed_array());
    }

    pub unsafe fn is_shared(&self, index: CanonicalTypeIndex) -> SharedFlag {
        self.canonical_types.index(index).is_shared
    }

    pub unsafe fn has_descriptor(&self, index: CanonicalTypeIndex) -> bool {
        self.canonical_types.index(index).descriptor.valid()
    }

    pub unsafe fn is_descriptor(&self, index: CanonicalTypeIndex) -> bool {
        self.canonical_types.index(index).describes.valid()
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/wasm/canonical_types.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
