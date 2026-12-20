// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/canonical-types.cc, src/wasm/canonical-types.h

use crate::include::v8_callbacks::OOMDetails;
use crate::lib::algorithm::{Eq, equal_2};
use crate::lib::array::array;
use crate::lib::atomic::{AtomicPtr, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl};
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::functional::bind_front;
use crate::lib::hash_table::eq_hash_const_iterator;
use crate::lib::memory::allocator;
use crate::lib::tuple::{
    TupleI8ArrayI8, TupleI8ArrayI8Usize, TupleI8ArrayI8Usize_2, TupleI8ArrayI8Usize_3,
    TupleI8ArrayU32FormattedStringPart, TupleI8ArrayUsize_20, TupleImplUsize_2, TupleMemberCanonicalEquality,
    __tuple_impl_3, __tuple_leaf, tuple, tuple_0, tuple_4,
};
use crate::lib::unordered_set::{UnorderedSetCanonicalGroup, UnorderedSetCanonicalSingletonGroup};
use crate::lib::vector::vector;
use crate::opaque::SharedFlagTag;
use crate::src::base::bounds::is_in_range_3;
use crate::src::base::hashing::{COLLIDING_HASH, HashValue, Hasher, hash};
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::{check_lt_2, cmp_eq_impl_i32_lhs, unreachable, v8_fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::string_format::{FormattedString, FormattedStringPartI8};
use crate::src::base::strong_alias::{SafeHeapObjectSize, SharedFlag, eq};
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::codegen::signature::{FunctionSig, Signature, SignatureBuilder};
use crate::src::common::globals::{AllocationType, HeapObjectReferenceType, MAX_INT, MAX_UINT32};
use crate::src::common::ptr_compr::MainCage;
use crate::src::copies::base::logging::{cmp_eq_impl_canonical_type_kind, cmp_gt_impl_lhs_u32};
use crate::src::copies::lib::algorithm::{equal_ptr_canonical_type, equal_ptr_canonical_value_type};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::heap::Heap;
use crate::src::heap::parked_scope::ParkedMutexGuard;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::objects::compressed_slots::CompressedMaybeObjectSlot;
use crate::src::objects::fixed_array::{DEFAULT_MODE, TaggedArrayBase, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::maybe_object::cleared_value;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::tagged::{Tagged, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::MaybeObject;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::utils::print_f;
use crate::src::wasm::std_object_sizes::{content_size, content_size_unordered_set};
use crate::src::wasm::struct_types::{
    BuilderImpl, CanonicalArrayType, CanonicalContType, CanonicalStructType, ComputeOffsets, StructType, StructTypeBase,
};
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalSigBuilder, CanonicalTypeIndex, CanonicalValueType, ModuleTypeIndex, NO_SUPER_TYPE, NO_TYPE,
    TypeIndex, ValueType, ValueTypeBase,
};
use crate::src::wasm::wasm_constants::INVALID_CANONICAL_INDEX;
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_limits::V8_MAX_WASM_TYPES;
use crate::src::wasm::wasm_module::{TypeDefinition, WasmModule};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::{Construct, Zone, ZoneSnapshot};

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
    pub unsafe fn destroy(this: *mut Self) {
        Mutex::destroy(&raw mut (*this).mutex);
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        UnorderedSetCanonicalSingletonGroup::destroy(&raw mut (*this).canonical_singleton_groups);
        UnorderedSetCanonicalGroup::destroy(&raw mut (*this).canonical_groups);
        vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::destroy(&raw mut (*this).canonical_supertypes);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalType {
    pub function_sig: *const CanonicalSig,
    pub supertype: CanonicalTypeIndex,
    pub descriptor: CanonicalTypeIndex,
    pub describes: CanonicalTypeIndex,
    pub kind: CanonicalTypeKind,
    pub is_final: bool,
    pub is_shared: SharedFlag,
}

impl CanonicalType {
    #[inline(always)]
    pub unsafe fn struct_type(&self) -> *mut *const CanonicalStructType {
        &raw const self.function_sig as *mut *const CanonicalStructType
    }

    #[inline(always)]
    pub unsafe fn array_type(&self) -> *mut *const CanonicalArrayType {
        &raw const self.function_sig as *mut *const CanonicalArrayType
    }

    #[inline(always)]
    pub unsafe fn cont_type(&self) -> *mut *const CanonicalContType {
        &raw const self.function_sig as *mut *const CanonicalContType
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
    pub function_sig: *const CanonicalSig,
}

impl CanonicalTypeUnion {
    #[inline(always)]
    pub unsafe fn struct_type(&self) -> *mut *const CanonicalStructType {
        &raw const self.function_sig as *mut *const CanonicalStructType
    }

    #[inline(always)]
    pub unsafe fn array_type(&self) -> *mut *const CanonicalArrayType {
        &raw const self.function_sig as *mut *const CanonicalArrayType
    }

    #[inline(always)]
    pub unsafe fn cont_type(&self) -> *mut *const CanonicalContType {
        &raw const self.function_sig as *mut *const CanonicalContType
    }
}

impl CanonicalType {
    // 1 unused byte in the struct.

    #[inline]
    pub unsafe fn new(
        sig: *const CanonicalSig,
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
        type_: *const CanonicalStructType,
        supertype: CanonicalTypeIndex,
        descriptor: CanonicalTypeIndex,
        describes: CanonicalTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) -> Self {
        let mut this = Self {
            function_sig: std::ptr::null::<CanonicalSig>(),
            supertype,
            descriptor,
            describes,
            kind: CanonicalTypeKind::Struct,
            is_final,
            is_shared,
        };
        *this.struct_type() = type_;
        this
    }

    #[inline]
    pub unsafe fn with_type(
        type_: *const CanonicalArrayType,
        supertype: CanonicalTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) -> Self {
        let mut this = Self {
            function_sig: std::ptr::null::<CanonicalSig>(),
            supertype,
            descriptor: CanonicalTypeIndex { base: NO_TYPE.base },
            describes: CanonicalTypeIndex { base: NO_TYPE.base },
            kind: CanonicalTypeKind::Array,
            is_final,
            is_shared,
        };
        *this.array_type() = type_;
        this
    }

    #[inline]
    pub unsafe fn with_type_canonical_cont_type(
        type_: *const CanonicalContType,
        supertype: CanonicalTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) -> Self {
        let mut this = Self {
            function_sig: std::ptr::null::<CanonicalSig>(),
            supertype,
            descriptor: CanonicalTypeIndex { base: NO_TYPE.base },
            describes: CanonicalTypeIndex { base: NO_TYPE.base },
            kind: CanonicalTypeKind::Cont,
            is_final,
            is_shared,
        };
        *this.cont_type() = type_;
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
        is_in_range_3(index.base.index, self.first.base.index, self.last.base.index)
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
    pub unsafe fn make_group_relative(this: *mut Self, index: CanonicalTypeIndex) -> u32 {
        let is_relative = if (*this).recgroup.contains(index) { 1i32 } else { 0i32 } as u32;
        let relative = index.base.index.wrapping_sub(is_relative * (*this).recgroup.first.base.index);
        (relative << 1) | is_relative
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, mut type_: CanonicalType) {
        // Add several pieces of information in a single number, for faster
        // hashing.
        let supertype_index = Self::make_group_relative(this, type_.supertype);
        const { assert!(MAX_CANONICAL_TYPES <= (MAX_UINT32 >> 3) as usize) };
        let metadata = (supertype_index << 2)
            | ((*SharedFlag::value_mut(&raw mut type_.is_shared) as u32) << 1)
            | type_.is_final as u32;
        Hasher::add::<u32>(&raw mut (*this).hasher, metadata);
        match type_.kind {
            CanonicalTypeKind::Function => {
                Self::add_canonical_sig(this, type_.function_sig);
            }
            CanonicalTypeKind::Struct => {
                let descriptor_index = Self::make_group_relative(this, type_.descriptor);
                let describes_index = Self::make_group_relative(this, type_.describes);
                // {make_group_relative} returns a value at most 1 bit bigger than
                // the max canonical index, which currently fits into 20 bits. So
                // by shifting left by 11, we're not truncating anything. (And even
                // if we did, it's just a hash, collisions are OK.)
                let desc = (descriptor_index << 11) ^ describes_index;
                Hasher::add::<u32>(&raw mut (*this).hasher, desc);
                Self::add_canonical_struct_type(this, *type_.struct_type());
            }
            CanonicalTypeKind::Array => {
                Self::add_canonical_array_type(this, *type_.array_type());
            }
            CanonicalTypeKind::Cont => {
                Self::add_canonical_cont_type(this, **type_.cont_type());
            }
        }
    }

    #[inline]
    pub unsafe fn add_canonical_value_type(this: *mut Self, value_type: CanonicalValueType) {
        if value_type.base.has_index() && (*this).recgroup.contains(value_type.ref_index()) {
            // For relative indexed types, add the relative index and the other bits
            // separately.
            // Shift the relative index by {MAX_CANONICAL_TYPES} to map it to a
            // different index space (note that collisions in hashing are OK
            // though).
            const { assert!(MAX_CANONICAL_TYPES <= (MAX_UINT32 / 2) as usize) };
            Hasher::add::<u32>(&raw mut (*this).hasher, value_type.all_bits_without_index());
            Hasher::add::<usize>(
                &raw mut (*this).hasher,
                value_type.ref_index().base.index.wrapping_sub((*this).recgroup.first.base.index) as usize
                    + MAX_CANONICAL_TYPES,
            );
        } else {
            Hasher::add_2::<CanonicalValueType, CanonicalValueType>(&raw mut (*this).hasher, value_type);
        }
    }

    #[inline]
    pub unsafe fn add_canonical_sig(this: *mut Self, sig: *const CanonicalSig) {
        Hasher::add::<usize>(
            &raw mut (*this).hasher,
            Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>),
        );
        let range = Signature::<CanonicalValueType>::all(sig as *const Signature<CanonicalValueType>);
        for type_ in rt::values(range.begin(), range.end()) {
            Self::add_canonical_value_type(this, type_);
        }
    }

    #[inline]
    pub unsafe fn add_canonical_struct_type(this: *mut Self, struct_type: *const CanonicalStructType) {
        Hasher::add_range::<iterator_range<*const bool>, bool>(
            &raw mut (*this).hasher,
            StructTypeBase::mutabilities(struct_type as *const StructTypeBase),
        );
        let range = CanonicalStructType::fields(struct_type);
        for at_1 in rt::each(range.begin(), range.end()) {
            let field = at_1 as *const ValueTypeBase;
            Self::add_canonical_value_type(this, CanonicalValueType { base: *field });
        }
    }

    #[inline]
    pub unsafe fn add_canonical_array_type(this: *mut Self, array_type: *const CanonicalArrayType) {
        Hasher::add::<bool>(&raw mut (*this).hasher, (*array_type).base.mutability());
        Self::add_canonical_value_type(this, (*array_type).element_type());
    }

    #[inline]
    pub unsafe fn add_canonical_cont_type(this: *mut Self, cont_type: CanonicalContType) {
        let cont_index = cont_type.contfun_typeindex();
        if (*this).recgroup.contains(cont_index) {
            Hasher::add::<usize>(
                &raw mut (*this).hasher,
                cont_index.base.index.wrapping_sub((*this).recgroup.first.base.index) as usize + MAX_CANONICAL_TYPES,
            );
        } else {
            Hasher::add::<u32>(&raw mut (*this).hasher, cont_index.base.index); // Not relative to this rec group
        }
    }

    #[inline]
    pub unsafe fn hash(self) -> usize {
        if V8_FLAGS.hashes_collide.to_bool() {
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
            let rel_type1 = index1.base.index.wrapping_sub(self.recgroup1.first.base.index);
            let rel_type2 = index2.base.index.wrapping_sub(self.recgroup2.first.base.index);
            if rel_type1 != rel_type2 {
                return false;
            }
        } else if !index1.eq(index2) {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn equal_type(this: *const Self, type1: *const CanonicalType, type2: *const CanonicalType) -> bool {
        if !(*this).equal_type_index((*type1).supertype, (*type2).supertype) {
            return false;
        }
        if (*type1).is_final != (*type2).is_final {
            return false;
        }
        if !eq::<SharedFlagTag>((*type1).is_shared, (*type2).is_shared) {
            return false;
        }
        match (*type1).kind {
            CanonicalTypeKind::Function => {
                matches!((*type2).kind, CanonicalTypeKind::Function)
                    && Self::equal_sig(this, (*type1).function_sig, (*type2).function_sig)
            }
            CanonicalTypeKind::Struct => {
                matches!((*type2).kind, CanonicalTypeKind::Struct)
                    && (*this).equal_type_index((*type1).descriptor, (*type2).descriptor)
                    && (*this).equal_type_index((*type1).describes, (*type2).describes)
                    && Self::equal_struct_type(this, *(*type1).struct_type(), *(*type2).struct_type())
            }
            CanonicalTypeKind::Array => {
                matches!((*type2).kind, CanonicalTypeKind::Array)
                    && (*this).equal_array_type(**(*type1).array_type(), **(*type2).array_type())
            }
            CanonicalTypeKind::Cont => {
                matches!((*type2).kind, CanonicalTypeKind::Cont)
                    && (*this).equal_cont_type(**(*type1).cont_type(), **(*type2).cont_type())
            }
        }
    }

    #[inline]
    pub unsafe fn equal_types(
        this: *const Self,
        types1: ConstVector<CanonicalType>,
        types2: ConstVector<CanonicalType>,
    ) -> bool {
        equal_ptr_canonical_type(
            types1.begin(),
            types1.end(),
            types2.begin(),
            types2.end(),
            bind_front::<*const Self, TupleMemberCanonicalEquality>(
                &mut rt::MemberFn::new(
                    Self::equal_type as unsafe fn(*const Self, *const CanonicalType, *const CanonicalType) -> bool,
                ),
                this,
            ),
        )
    }

    #[inline]
    pub unsafe fn equal_value_type(self, type1: CanonicalValueType, type2: CanonicalValueType) -> bool {
        let indexed = type1.base.has_index();
        if indexed != type2.base.has_index() {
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
    pub unsafe fn equal_sig(this: *const Self, sig1: *const CanonicalSig, sig2: *const CanonicalSig) -> bool {
        if Signature::<CanonicalValueType>::parameter_count(sig1 as *const Signature<CanonicalValueType>)
            != Signature::<CanonicalValueType>::parameter_count(sig2 as *const Signature<CanonicalValueType>)
        {
            return false;
        }
        equal_ptr_canonical_value_type(
            Signature::<CanonicalValueType>::all(sig1 as *const Signature<CanonicalValueType>).begin(),
            Signature::<CanonicalValueType>::all(sig1 as *const Signature<CanonicalValueType>).end(),
            Signature::<CanonicalValueType>::all(sig2 as *const Signature<CanonicalValueType>).begin(),
            Signature::<CanonicalValueType>::all(sig2 as *const Signature<CanonicalValueType>).end(),
            bind_front::<*const Self, TupleMemberCanonicalEquality>(
                &mut rt::MemberFn::new(Self::equal_value_type_by_pointer as unsafe fn(*const Self, u32, u32) -> bool),
                this,
            ),
        )
    }

    #[inline]
    pub unsafe fn equal_struct_type(
        this: *const Self,
        type1: *const CanonicalStructType,
        type2: *const CanonicalStructType,
    ) -> bool {
        // Compare fields, including a check that the size is the same.
        // Compare mutabilities, skipping the check for the size.
        equal_ptr_canonical_value_type(
            CanonicalStructType::fields(type1).begin(),
            CanonicalStructType::fields(type1).end(),
            CanonicalStructType::fields(type2).begin(),
            CanonicalStructType::fields(type2).end(),
            bind_front::<*const Self, TupleMemberCanonicalEquality>(
                &mut rt::MemberFn::new(Self::equal_value_type_by_pointer as unsafe fn(*const Self, u32, u32) -> bool),
                this,
            ),
        ) && equal_2::<bool>(
            StructTypeBase::mutabilities(type1 as *const StructTypeBase).begin(),
            StructTypeBase::mutabilities(type1 as *const StructTypeBase).end(),
            StructTypeBase::mutabilities(type2 as *const StructTypeBase).begin(),
        )
    }

    #[inline]
    pub unsafe fn equal_array_type(self, type1: CanonicalArrayType, type2: CanonicalArrayType) -> bool {
        type1.base.mutability() == type2.base.mutability()
            && self.equal_value_type(type1.element_type(), type2.element_type())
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
    pub unsafe fn new(zone: *mut Zone, size: usize, first: CanonicalTypeIndex) -> Self {
        // size >= 2; otherwise a `CanonicalSingletonGroup` should have been used.
        Self { types: Zone::allocate_vector::<CanonicalType>(zone, size), first }
    }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        let last = CanonicalTypeIndex {
            base: TypeIndex {
                index: (*this).first.base.index.wrapping_add((*this).types.size().wrapping_sub(1) as u32),
            },
        };
        let other_last = CanonicalTypeIndex {
            base: TypeIndex {
                index: (*other).first.base.index.wrapping_add((*other).types.size().wrapping_sub(1) as u32),
            },
        };
        let equality = CanonicalEquality::new(
            RecursionGroupRange { first: (*this).first, last },
            RecursionGroupRange { first: (*other).first, last: other_last },
        );
        CanonicalEquality::equal_types(
            &raw const equality,
            (*this).types.to_canonical_type_vector(),
            (*other).types.to_canonical_type_vector(),
        )
    }

    #[inline]
    pub unsafe fn hash_value(this: *const Self) -> usize {
        let last = CanonicalTypeIndex {
            base: TypeIndex {
                index: (*this).first.base.index.wrapping_add((*this).types.size() as u32).wrapping_sub(1),
            },
        };
        let mut hasher = CanonicalHashing::new(RecursionGroupRange { first: (*this).first, last });
        for t in rt::values((*this).types.begin(), (*this).types.end()) {
            CanonicalHashing::add(&raw mut hasher, t);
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
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        let equality = CanonicalEquality::new(
            RecursionGroupRange { first: (*this).index, last: (*this).index },
            RecursionGroupRange { first: (*other).index, last: (*other).index },
        );
        CanonicalEquality::equal_type(&raw const equality, &raw const (*this).type_, &raw const (*other).type_)
    }

    #[inline]
    pub unsafe fn hash_value(this: *const Self) -> usize {
        let mut hasher = CanonicalHashing::new(RecursionGroupRange { first: (*this).index, last: (*this).index });
        CanonicalHashing::add(&raw mut hasher, (*this).type_);
        hasher.hash()
    }
}

#[cfg(not(feature = "libv8.so"))]
/// Conceptually a vector of CanonicalType. Modification generally requires
/// synchronization, read-only access can be done without locking.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalTypeVector {
    pub segments: [AtomicPtr<*mut CanonicalTypeVectorSegment>; CanonicalTypeVector::NUM_SEGMENTS as usize],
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
    pub content: [AtomicPtr<*const CanonicalType>; CanonicalTypeVector::SEGMENT_SIZE as usize],
}

#[cfg(not(feature = "libv8.so"))]
impl CanonicalTypeVectorSegment {
    #[inline]
    pub unsafe fn index(this: *const Self, index: u32) -> *const CanonicalType {
        __atomic_base::<*const CanonicalType, __cxx_atomic_base_impl<*const CanonicalType>>::load(
            (&raw const (*this).content as *const AtomicPtr<*const CanonicalType>).offset(index as isize)
                as *const __atomic_base<*const CanonicalType, __cxx_atomic_base_impl<*const CanonicalType>>,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, index: u32, type_: *const CanonicalType) {
        __atomic_base::<*const CanonicalType, __cxx_atomic_base_impl<*const CanonicalType>>::store(
            (&raw mut (*this).content as *mut AtomicPtr<*const CanonicalType>).offset(index as isize)
                as *mut __atomic_base<*const CanonicalType, __cxx_atomic_base_impl<*const CanonicalType>>,
            type_,
            MEMORY_ORDER_RELAXED,
        );
    }
}

impl CanonicalTypeVector {
    pub const SEGMENT_SIZE: u32 = 2048;

    pub const NUM_SEGMENTS: u32 =
        ((MAX_CANONICAL_TYPES + Self::SEGMENT_SIZE as usize - 1) / Self::SEGMENT_SIZE as usize) as u32;

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn index(this: *const Self, index: CanonicalTypeIndex) -> *const CanonicalType {
        let segment_idx = index.base.index / Self::SEGMENT_SIZE;
        // Only check against the static constant here; uninitialized segments are
        // {nullptr}, so accessing them crashes.
        let _cmp = cmp_gt_impl_lhs_u32(Self::NUM_SEGMENTS, segment_idx);
        rt::check!(_cmp, v8_fatal, c"kNumSegments > segment_idx");
        let segment = __atomic_base::<
            *mut CanonicalTypeVectorSegment,
            __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>,
        >::load(
            (&raw const (*this).segments as *const AtomicPtr<*mut CanonicalTypeVectorSegment>)
                .offset(segment_idx as isize)
                as *const __atomic_base<
                    *mut CanonicalTypeVectorSegment,
                    __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>,
                >,
            MEMORY_ORDER_RELAXED,
        );
        let type_ = CanonicalTypeVectorSegment::index(segment, index.base.index % Self::SEGMENT_SIZE);
        // DCHECK is sufficient as returning {nullptr} is safe.
        type_
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reserve(this: *mut Self, size: u32, zone: *mut Zone) {
        let mut segment_idx = size / Self::SEGMENT_SIZE;
        // Stop on the first segment (iterating backwards) which already exists.
        while __atomic_base::<*mut CanonicalTypeVectorSegment, __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>>::load((&raw mut (*this).segments as *mut AtomicPtr<*mut CanonicalTypeVectorSegment>).offset(segment_idx as isize) as *const __atomic_base<*mut CanonicalTypeVectorSegment, __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>>, MEMORY_ORDER_RELAXED).is_null() {
            __atomic_base::<*mut CanonicalTypeVectorSegment, __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>>::store((&raw mut (*this).segments as *mut AtomicPtr<*mut CanonicalTypeVectorSegment>).offset(segment_idx as isize) as *mut __atomic_base<*mut CanonicalTypeVectorSegment, __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>>, Zone::make_2::<CanonicalTypeVectorSegment>(zone), MEMORY_ORDER_RELAXED);
            let is = segment_idx == 0;
            segment_idx = segment_idx.wrapping_sub(1);
            if is {
                break;
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set(this: *mut Self, index: CanonicalTypeIndex, type_: *const CanonicalType) {
        // No checking needed, this is only executed after CheckMaxCanonicalIndex.
        let segment_idx = index.base.index / Self::SEGMENT_SIZE;
        let segment = __atomic_base::<
            *mut CanonicalTypeVectorSegment,
            __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>,
        >::load(
            (&raw mut (*this).segments as *mut AtomicPtr<*mut CanonicalTypeVectorSegment>).offset(segment_idx as isize)
                as *const __atomic_base<
                    *mut CanonicalTypeVectorSegment,
                    __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>,
                >,
            MEMORY_ORDER_RELAXED,
        );
        CanonicalTypeVectorSegment::set(segment, index.base.index % Self::SEGMENT_SIZE, type_);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn clear_for_testing(this: *mut Self) {
        for i in 0..Self::NUM_SEGMENTS {
            if __atomic_base::<*mut CanonicalTypeVectorSegment, __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>>::load((&raw mut (*this).segments as *mut AtomicPtr<*mut CanonicalTypeVectorSegment>).offset(i as isize) as *const __atomic_base<*mut CanonicalTypeVectorSegment, __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>>, MEMORY_ORDER_RELAXED).is_null() {
                break;
            }
            __atomic_base::<*mut CanonicalTypeVectorSegment, __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>>::store((&raw mut (*this).segments as *mut AtomicPtr<*mut CanonicalTypeVectorSegment>).offset(i as isize) as *mut __atomic_base<*mut CanonicalTypeVectorSegment, __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>>, std::ptr::null_mut::<CanonicalTypeVectorSegment>(), MEMORY_ORDER_RELAXED);
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CanonicalTypeVectorSegment {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).content as *mut AtomicPtr<*const CanonicalType>,
            rt::len(&raw const (*this).content),
            |e_1| *e_1 = AtomicPtr::<*const CanonicalType>::new(),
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
    pub unsafe fn get_subtyping_depth_slow(this: *const Self, index: CanonicalTypeIndex) -> u8 {
        let mut depth: u8 = 0;
        let mut type_ = CanonicalTypeVector::index(&raw const (*this).canonical_types, index);
        while (*type_).supertype.base.valid() {
            type_ = CanonicalTypeVector::index(&raw const (*this).canonical_types, (*type_).supertype);
            depth = depth.wrapping_add(1);
        }
        depth
    }
}

impl CanonicalType {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        *(&raw mut (*this).function_sig as *mut CanonicalTypeUnion) =
            *(&raw mut (*other).function_sig as *mut CanonicalTypeUnion);
        (*this).supertype = (*other).supertype;
        (*this).descriptor = (*other).descriptor;
        (*this).describes = (*other).describes;
        (*this).kind = (*other).kind;
        (*this).is_final = (*other).is_final;
        (*this).is_shared = (*other).is_shared;
        this
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CanonicalTypeVector {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).segments as *mut AtomicPtr<*mut CanonicalTypeVectorSegment>,
            rt::len(&raw const (*this).segments),
            |e_1| *e_1 = AtomicPtr::<*mut CanonicalTypeVectorSegment>::new(),
        );
    }
}

rt::forward!(CanonicalGroup as Eq: eq(this: *const Self, other: *const Self) -> bool = Self::eq);
rt::forward!(CanonicalGroup as HashValue: hash_value(this: *const Self) -> usize = Self::hash_value);
rt::forward!(CanonicalSingletonGroup as Eq: eq(this: *const Self, other: *const Self) -> bool = Self::eq);
rt::forward!(CanonicalSingletonGroup as HashValue: hash_value(this: *const Self) -> usize = Self::hash_value);
rt::forward!(CanonicalTypeVectorSegment as Construct: construct(this: *mut Self) = Self::construct);

pub unsafe fn get_type_canonicalizer() -> *mut TypeCanonicalizer { WasmEngine::type_canonicalizer(get_wasm_engine()) }

impl TypeCanonicalizer {
    pub unsafe fn construct(this: *mut Self) {
        (*this).canonical_supertypes = vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::new();
        (*this).canonical_groups = UnorderedSetCanonicalGroup::new();
        (*this).canonical_singleton_groups = UnorderedSetCanonicalSingletonGroup::new();
        CanonicalTypeVector::construct(&raw mut (*this).canonical_types);
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"canonical type zone".as_ptr());
        Mutex::construct(&raw mut (*this).mutex);
        Self::add_predefined_types(this);
    }

    pub unsafe fn add_recursive_group_wasm_module(this: *mut Self, module: *mut WasmModule, size: u32) {
        if size == 0 {
            return;
        }
        // If the caller knows statically that {size == 1}, it should have called
        // {add_recursive_singleton_group} directly. For cases where this is not
        // statically determined we add this dispatch here.
        if size == 1 {
            Self::add_recursive_singleton_group(this, module);
            return;
        }
        let start_index = (vector::<TypeDefinition, allocator<TypeDefinition>>::size(&raw const (*module).types)
            as u32)
            .wrapping_sub(size);
        // Multiple threads could try to register recursive groups concurrently.
        // TODO(manoskouk): Investigate if we can fine-grain the synchronization.
        let _mutex_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        // Compute the first canonical index in the recgroup in the case that it does
        // not already exist.
        if size as usize
            > MAX_CANONICAL_TYPES.wrapping_sub(vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::size(
                &raw const (*this).canonical_supertypes,
            ))
        {
            let oom_detail = FormattedString::<TupleI8ArrayI8Usize>::shl::<u32>(
                &FormattedString::<TupleI8ArrayUsize_20>::shl::<11>(
                    &FormattedString::<TupleI8ArrayI8<FormattedStringPartI8<[i8; 13]>>>::shl::<usize>(
                        &FormattedString::<tuple_0>::shl_i8::<13>(
                            &FormattedString::<tuple_0>::new(),
                            rt::literal(b"Previously: \0"),
                        ),
                        vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::size(
                            &raw const (*this).canonical_supertypes,
                        ),
                    ),
                    rt::literal(b", adding: \0"),
                ),
                size,
            );
            V8::fatal_process_out_of_memory(
                std::ptr::null_mut::<Isolate>(),
                c"too many canonicalized types".as_ptr(),
                &OOMDetails {
                    is_heap_oom: false,
                    detail: array::<i8, 53>::data_mut(
                        &mut FormattedString::<TupleI8ArrayU32FormattedStringPart>::print_to_array(
                            &raw const oom_detail,
                        ),
                    ),
                },
            );
        }
        let first_new_canonical_index = CanonicalTypeIndex {
            base: TypeIndex {
                index: vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::size(
                    &raw const (*this).canonical_supertypes,
                ) as u32,
            },
        };
        // Create a snapshot of the zone; this will be restored in case we find a
        // matching recursion group.
        let zone_snapshot = Zone::snapshot(&raw const (*this).zone);
        let mut group = CanonicalGroup::new(&raw mut (*this).zone, size as usize, first_new_canonical_index);
        let mut i: u32 = 0;
        while i < size {
            let mut t = Self::canonicalize_type_def(
                this,
                module,
                ModuleTypeIndex { base: TypeIndex { index: start_index } },
                first_new_canonical_index,
                i,
            );
            CanonicalType::assign_move(group.types.index(i as usize), &raw mut t);
            i += 1;
        }
        let canonical_index = Self::find_canonical_group(this, &raw const group);
        if canonical_index.base.valid() {
            // Delete zone memory from {canonicalize_type_def} and {CanonicalGroup}.
            ZoneSnapshot::restore(&raw const zone_snapshot, &raw mut (*this).zone);
            // Identical group found. Map new types to the old types's canonical
            // representatives.
            let mut i: u32 = 0;
            while i < size {
                let existing_type_index =
                    CanonicalTypeIndex { base: TypeIndex { index: canonical_index.base.index.wrapping_add(i) } };
                *vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::index_mut(
                    &raw mut (*module).isorecursive_canonical_type_ids,
                    start_index.wrapping_add(i) as usize,
                ) = existing_type_index;
                i += 1;
            }
            return;
        }
        vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::resize(
            &raw mut (*this).canonical_supertypes,
            first_new_canonical_index.base.index.wrapping_add(size) as usize,
        );
        CanonicalTypeVector::reserve(
            &raw mut (*this).canonical_types,
            first_new_canonical_index.base.index.wrapping_add(size),
            &raw mut (*this).zone,
        );
        let mut i: u32 = 0;
        while i < size {
            let canonical_type = group.types.index(i as usize);
            let canonical_id =
                CanonicalTypeIndex { base: TypeIndex { index: first_new_canonical_index.base.index.wrapping_add(i) } };
            // {CanonicalGroup} allocates types in the Zone.
            CanonicalTypeVector::set(&raw mut (*this).canonical_types, canonical_id, canonical_type);
            *vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::index_mut(
                &raw mut (*this).canonical_supertypes,
                canonical_id.base.index as usize,
            ) = (*canonical_type).supertype;
            *vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::index_mut(
                &raw mut (*module).isorecursive_canonical_type_ids,
                start_index.wrapping_add(i) as usize,
            ) = canonical_id;
            i += 1;
        }
        // Check that this canonical ID is not used yet.
        UnorderedSetCanonicalGroup::emplace::<*mut CanonicalGroup, *mut CanonicalGroup>(
            &raw mut (*this).canonical_groups,
            &raw mut group,
        );
    }

    pub unsafe fn add_recursive_singleton_group(this: *mut Self, module: *mut WasmModule) {
        let type_index = vector::<TypeDefinition, allocator<TypeDefinition>>::size(&raw const (*module).types)
            .wrapping_sub(1) as u32;
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::size(&raw const (*this).canonical_supertypes)
            == MAX_CANONICAL_TYPES
        {
            let oom_detail = FormattedString::<TupleI8ArrayUsize_20>::shl::<24>(
                &FormattedString::<TupleI8ArrayI8<FormattedStringPartI8<[i8; 13]>>>::shl::<usize>(
                    &FormattedString::<tuple_0>::shl_i8::<13>(
                        &FormattedString::<tuple_0>::new(),
                        rt::literal(b"Previously: \0"),
                    ),
                    vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::size(
                        &raw const (*this).canonical_supertypes,
                    ),
                ),
                rt::literal(b", adding: 1 (singleton)\0"),
            );
            V8::fatal_process_out_of_memory(
                std::ptr::null_mut::<Isolate>(),
                c"too many canonicalized types".as_ptr(),
                &OOMDetails {
                    is_heap_oom: false,
                    detail: array::<i8, 56>::data_mut(&mut FormattedString::<TupleI8ArrayI8Usize_2>::print_to_array(
                        &raw const oom_detail,
                    )),
                },
            );
        }
        let new_canonical_index = CanonicalTypeIndex {
            base: TypeIndex {
                index: vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::size(
                    &raw const (*this).canonical_supertypes,
                ) as u32,
            },
        };
        // Snapshot the zone before allocating the new type; the zone will be reset if
        // we find an identical type.
        let zone_snapshot = Zone::snapshot(&raw const (*this).zone);
        let type_ = Self::canonicalize_type_def(
            this,
            module,
            ModuleTypeIndex { base: TypeIndex { index: type_index } },
            new_canonical_index,
            0,
        );
        let mut group = CanonicalSingletonGroup { type_, index: new_canonical_index };
        let index = Self::find_canonical_group_canonical_singleton_group(this, &raw const group);
        if index.base.valid() {
            ZoneSnapshot::restore(&raw const zone_snapshot, &raw mut (*this).zone);
            *vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::index_mut(
                &raw mut (*module).isorecursive_canonical_type_ids,
                type_index as usize,
            ) = index;
            return;
        }
        // Check that the new canonical ID is not used yet.
        // {group.type} is stack-allocated, whereas {canonical_singleton_groups}
        // creates a long-lived zone-allocated copy of it.
        let stored_group = UnorderedSetCanonicalSingletonGroup::emplace::<
            *mut CanonicalSingletonGroup,
            *mut CanonicalSingletonGroup,
        >(&raw mut (*this).canonical_singleton_groups, &raw mut group)
        .first;
        vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::push_back_copy(
            &raw mut (*this).canonical_supertypes,
            type_.supertype,
        );
        CanonicalTypeVector::reserve(
            &raw mut (*this).canonical_types,
            new_canonical_index.base.index.wrapping_add(1),
            &raw mut (*this).zone,
        );
        CanonicalTypeVector::set(
            &raw mut (*this).canonical_types,
            new_canonical_index,
            &raw const (*stored_group.arrow()).type_,
        );
        *vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::index_mut(
            &raw mut (*module).isorecursive_canonical_type_ids,
            type_index as usize,
        ) = new_canonical_index;
    }

    pub unsafe fn add_recursive_group(this: *mut Self, sig: *const FunctionSig) -> CanonicalTypeIndex {
        let final_ = true;
        // Because of the checks above, we can treat the type_def as canonical.
        // TODO(366180605): It would be nice to not have to rely on a cast here.
        // Is there a way to avoid it? In the meantime, these asserts provide at
        // least partial assurances that the cast is safe:
        const { assert!(size_of::<CanonicalValueType>() == size_of::<ValueType>()) };
        let mut canonical = CanonicalType::new(
            sig as *const CanonicalSig,
            CanonicalTypeIndex { base: NO_SUPER_TYPE.base },
            final_,
            SharedFlag::new(false),
        );
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::size(&raw const (*this).canonical_supertypes)
            == MAX_CANONICAL_TYPES
        {
            let oom_detail = FormattedString::<TupleI8ArrayUsize_20>::shl::<26>(
                &FormattedString::<TupleI8ArrayI8<FormattedStringPartI8<[i8; 13]>>>::shl::<usize>(
                    &FormattedString::<tuple_0>::shl_i8::<13>(
                        &FormattedString::<tuple_0>::new(),
                        rt::literal(b"Previously: \0"),
                    ),
                    vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::size(
                        &raw const (*this).canonical_supertypes,
                    ),
                ),
                rt::literal(b", adding: 1 (functionsig)\0"),
            );
            V8::fatal_process_out_of_memory(
                std::ptr::null_mut::<Isolate>(),
                c"too many canonicalized types".as_ptr(),
                &OOMDetails {
                    is_heap_oom: false,
                    detail: array::<i8, 58>::data_mut(&mut FormattedString::<TupleI8ArrayI8Usize_3>::print_to_array(
                        &raw const oom_detail,
                    )),
                },
            );
        }
        // Fast path lookup before canonicalizing (== copying into the
        // TypeCanonicalizer's zone) the function signature.
        let new_canonical_index = CanonicalTypeIndex {
            base: TypeIndex {
                index: vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::size(
                    &raw const (*this).canonical_supertypes,
                ) as u32,
            },
        };
        let index = Self::find_canonical_group_canonical_singleton_group(
            this,
            &CanonicalSingletonGroup { type_: canonical, index: new_canonical_index },
        );
        if index.base.valid() {
            return index;
        }
        // Copy into this class's zone to store this as a new canonical function type.
        let mut builder = CanonicalSigBuilder::new(
            &raw mut (*this).zone,
            FunctionSig::return_count(sig),
            FunctionSig::parameter_count(sig),
        );
        let range = FunctionSig::returns(sig);
        for ret_ in rt::values(range.begin(), range.end()) {
            SignatureBuilder::<CanonicalSig, CanonicalValueType>::add_return(
                &raw mut builder.base,
                CanonicalValueType { base: ret_.base },
            );
        }
        let range_2 = FunctionSig::parameters(sig);
        for param in rt::values(range_2.begin(), range_2.end()) {
            SignatureBuilder::<CanonicalSig, CanonicalValueType>::add_param(
                &raw mut builder.base,
                CanonicalValueType { base: param.base },
            );
        }
        canonical.function_sig = CanonicalSigBuilder::get(&raw const builder, new_canonical_index);
        let mut group = CanonicalSingletonGroup { type_: canonical, index: new_canonical_index };
        // Copying the signature shouldn't make a difference: There is no match.
        // Check that the new canonical ID is not used yet.
        // {group.type} is stack-allocated, whereas {canonical_singleton_groups}
        // creates a long-lived zone-allocated copy of it.
        let stored_group = UnorderedSetCanonicalSingletonGroup::emplace::<
            *mut CanonicalSingletonGroup,
            *mut CanonicalSingletonGroup,
        >(&raw mut (*this).canonical_singleton_groups, &raw mut group)
        .first
        .deref();
        vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::push_back_move(
            &raw mut (*this).canonical_supertypes,
            CanonicalTypeIndex { base: NO_SUPER_TYPE.base },
        );
        CanonicalTypeVector::reserve(
            &raw mut (*this).canonical_types,
            new_canonical_index.base.index.wrapping_add(1),
            &raw mut (*this).zone,
        );
        CanonicalTypeVector::set(
            &raw mut (*this).canonical_types,
            new_canonical_index,
            &raw const (*stored_group).type_,
        );
        new_canonical_index
    }

    pub unsafe fn lookup_function_signature(this: *const Self, index: CanonicalTypeIndex) -> *const CanonicalSig {
        let type_ = CanonicalTypeVector::index(&raw const (*this).canonical_types, index);
        let _cmp = cmp_eq_impl_canonical_type_kind((*type_).kind, CanonicalTypeKind::Function);
        rt::check!(_cmp, v8_fatal, c"type->kind == CanonicalType::kFunction");
        (*type_).function_sig
    }

    pub unsafe fn lookup_struct(this: *const Self, index: CanonicalTypeIndex) -> *const CanonicalStructType {
        let type_ = CanonicalTypeVector::index(&raw const (*this).canonical_types, index);
        let _cmp = cmp_eq_impl_canonical_type_kind((*type_).kind, CanonicalTypeKind::Struct);
        rt::check!(_cmp, v8_fatal, c"type->kind == CanonicalType::kStruct");
        *(*type_).struct_type()
    }

    pub unsafe fn lookup_array(this: *const Self, index: CanonicalTypeIndex) -> *const CanonicalArrayType {
        let type_ = CanonicalTypeVector::index(&raw const (*this).canonical_types, index);
        let _cmp = cmp_eq_impl_canonical_type_kind((*type_).kind, CanonicalTypeKind::Array);
        rt::check!(_cmp, v8_fatal, c"type->kind == CanonicalType::kArray");
        *(*type_).array_type()
    }

    pub unsafe fn add_predefined_singleton_group(
        this: *mut Self,
        index: CanonicalTypeIndex,
        type_: *const CanonicalType,
    ) {
        let mut group = CanonicalSingletonGroup { type_: *type_, index };
        let stored_group = UnorderedSetCanonicalSingletonGroup::emplace::<
            *mut CanonicalSingletonGroup,
            *mut CanonicalSingletonGroup,
        >(&raw mut (*this).canonical_singleton_groups, &raw mut group)
        .first
        .deref();
        CanonicalTypeVector::set(&raw mut (*this).canonical_types, index, &raw const (*stored_group).type_);
        vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::emplace_back_13(
            &raw mut (*this).canonical_supertypes,
            CanonicalTypeIndex { base: NO_SUPER_TYPE.base },
        );
    }

    pub unsafe fn add_predefined_types(this: *mut Self) {
        // Array types.
        CanonicalTypeVector::reserve(
            &raw mut (*this).canonical_types,
            Self::NUMBER_OF_PREDEFINED_TYPES,
            &raw mut (*this).zone,
        );
        for at_1 in rt::each_in(PREDEFINED_ARRAY_TYPES.p()) {
            let (index, element_type, sharedness) = (*at_1).parts();
            let type_ = Zone::make::<CanonicalArrayType>(
                &raw mut (*this).zone,
                CanonicalArrayType::new(element_type, ADD_PREDEFINED_TYPES_MUTABLE, sharedness),
            );
            Self::add_predefined_singleton_group(
                this,
                index,
                &CanonicalType::with_type(type_, NO_SUPER, ADD_PREDEFINED_TYPES_FINAL, sharedness),
            );
        }
        // Signature types.
        for at_2 in rt::each_in(PREDEFINED_SIGS.p()) {
            let (index, return_count, parameter_count, reps) = (*at_2).parts();
            let type_ = Zone::make_canonical_sig(&raw mut (*this).zone, return_count, parameter_count, reps, index);
            Self::add_predefined_singleton_group(
                this,
                index,
                &CanonicalType::new(type_, NO_SUPER, ADD_PREDEFINED_TYPES_FINAL, SharedFlag::new(false)),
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
                    __value: SharedFlag { value: false, _of: std::marker::PhantomData },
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
                    __value: SharedFlag { value: true, _of: std::marker::PhantomData },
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
                    __value: SharedFlag { value: false, _of: std::marker::PhantomData },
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
                    __value: SharedFlag { value: true, _of: std::marker::PhantomData },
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
                    __value: SharedFlag { value: false, _of: std::marker::PhantomData },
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
                    __value: SharedFlag { value: false, _of: std::marker::PhantomData },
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

pub static PREDEFINED_SIGS: rt::Const<[tuple_4<CanonicalTypeIndex, usize, usize, *const CanonicalValueType>; 25]> =
    rt::Const::new([
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 6 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 1 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_E_I.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 7 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 1 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_T_I.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 8 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 1 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_E_RR.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 9 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 1 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_T_SS.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 10 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 2 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_E_RR.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 11 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 2 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_T_SS.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 12 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 3 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_E_RII.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 13 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 3 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_T_SII.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 14 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 1 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_I_RI.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 15 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 1 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_I_SI.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 16 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 2 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_I_RI.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 17 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 2 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_I_SI.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 18 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 2 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_I_RR.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 19 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 2 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_I_SS.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 20 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 3 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_E_A16II.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 21 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 3 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_T_AS16II.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 22 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 3 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_I_RA16I.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 23 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 3 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_I_SAS16I.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 24 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 3 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_I_RA8I.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 25 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 3 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_I_SAS8I.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 26 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 1 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_N8_R.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 27 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 1 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_NS8_S.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 28 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 3 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_E_A8II.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 29 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 1 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 3 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_T_AS8II.p() as *const CanonicalValueType,
                },
            },
        },
        tuple_4::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
            __base: TupleImplUsize_2::<CanonicalTypeIndex, usize, usize, *const CanonicalValueType> {
                base___tuple_leaf: __tuple_leaf::<0, CanonicalTypeIndex> {
                    __value: CanonicalTypeIndex { base: TypeIndex { index: 30 } },
                },
                base___tuple_leaf_: __tuple_leaf::<1, usize> { __value: 0 },
                base___tuple_leaf__: __tuple_leaf::<2, usize> { __value: 4 },
                base___tuple_leaf___: __tuple_leaf::<3, *const CanonicalValueType> {
                    __value: REPS_CONFIGURE_ALL.p() as *const CanonicalValueType,
                },
            },
        },
    ]);

impl TypeCanonicalizer {
    /// Returns if {sub_index} is a canonical subtype of {super_type}, which must
    /// be an indexed type. Interprets {sub_index} as (exact sub_index), which is
    /// appropriate for checking the actual type of a thing against a required
    /// type.
    pub unsafe fn is_canonical_subtype(
        this: *mut Self,
        sub_index: CanonicalTypeIndex,
        super_type: CanonicalValueType,
    ) -> bool {
        // Fast path without synchronization:
        if sub_index.eq(super_type.ref_index()) {
            return true;
        }
        // If the supertype is exact, then only the equality case above is
        // successful.
        if super_type.base.is_exact() {
            return false;
        }
        // Multiple threads could try to register and access recursive groups
        // concurrently.
        // TODO(manoskouk): Investigate if we can improve this synchronization.
        let _mutex_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        Self::is_canonical_subtype_locked(this, sub_index, super_type.ref_index())
    }

    pub unsafe fn is_canonical_subtype_locked(
        this: *const Self,
        mut sub_index: CanonicalTypeIndex,
        super_index: CanonicalTypeIndex,
    ) -> bool {
        while sub_index.base.valid() {
            if sub_index.eq(super_index) {
                return true;
            }
            // TODO(jkummerow): Investigate if replacing this with
            // `sub_index = canonical_types[sub_index].supertype;`
            // has acceptable performance, which would allow us to save the memory
            // cost of storing {canonical_supertypes}.
            sub_index = *vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::index(
                &raw const (*this).canonical_supertypes,
                sub_index.base.index as usize,
            );
        }
        false
    }

    pub unsafe fn is_heap_subtype(this: *const Self, sub: CanonicalTypeIndex, super_: CanonicalTypeIndex) -> bool {
        let _mutex_guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex));
        Self::is_canonical_subtype_locked(this, sub, super_)
    }

    pub unsafe fn empty_storage_for_testing(this: *mut Self) {
        // Any remaining native modules might reference the types we're about to
        // clear.
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(WasmEngine::native_module_count(get_wasm_engine()), 0);
        rt::check!(_cmp, v8_fatal, c"GetWasmEngine()->NativeModuleCount() == 0");
        let _mutex_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        CanonicalTypeVector::clear_for_testing(&raw mut (*this).canonical_types);
        vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::clear(&raw mut (*this).canonical_supertypes);
        UnorderedSetCanonicalGroup::clear_2(&raw mut (*this).canonical_groups);
        UnorderedSetCanonicalSingletonGroup::clear_2(&raw mut (*this).canonical_singleton_groups);
        Zone::reset(&raw mut (*this).zone);
        Self::add_predefined_types(this);
    }

    /// Canonicalize the module-specific type at `recgroup_start +
    /// offset_in_recgroup` within the recursion group starting at
    /// `recgroup_start`, using `canonical_recgroup_start` as the start offset of
    /// types within the recursion group.
    pub unsafe fn canonicalize_type_def(
        this: *mut Self,
        module: *const WasmModule,
        recgroup_start: ModuleTypeIndex,
        canonical_recgroup_start: CanonicalTypeIndex,
        offset_in_recgroup: u32,
    ) -> CanonicalType {
        let canonicalize_type_index = move |type_index: ModuleTypeIndex| -> CanonicalTypeIndex {
            if !type_index.base.valid() {
                return CanonicalTypeIndex::invalid();
            }
            if lt_strong_ordering_2(type_index.cmp(recgroup_start), CmpUnspecifiedParam { _empty: 0 }) {
                // This references a type from an earlier recgroup; use the
                // already-canonicalized type index.
                return WasmModule::canonical_type_id(module, type_index);
            }
            // For types within the same recgroup, generate indexes assuming that this
            // is a new canonical recgroup. To prevent truncation in the
            // CanonicalValueType's bit field, we must check the range here.
            let new_index = canonical_recgroup_start
                .base
                .index
                .wrapping_add(type_index.base.index.wrapping_sub(recgroup_start.base.index));
            if new_index as usize >= MAX_CANONICAL_TYPES {
                V8::fatal_process_out_of_memory(
                    std::ptr::null_mut::<Isolate>(),
                    c"too many canonicalized types".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            CanonicalTypeIndex { base: TypeIndex { index: new_index } }
        };
        let canonicalize_value_type = move |type_: ValueType| -> CanonicalValueType {
            if !type_.base.has_index() {
                return CanonicalValueType { base: type_.base };
            }
            const { assert!(MAX_CANONICAL_TYPES <= (1i32 << ValueTypeBase::NUM_INDEX_BITS) as usize) };
            type_.canonicalize(canonicalize_type_index(type_.ref_index()))
        };
        let module_type_index =
            ModuleTypeIndex { base: TypeIndex { index: recgroup_start.base.index.wrapping_add(offset_in_recgroup) } };
        let mut type_ = *WasmModule::type_(module, module_type_index);
        let supertype: CanonicalTypeIndex = canonicalize_type_index(type_.supertype);
        match type_.kind {
            TypeDefinition::FUNCTION => {
                let original_sig = type_.function_sig;
                let mut builder = CanonicalSigBuilder::new(
                    &raw mut (*this).zone,
                    FunctionSig::return_count(original_sig),
                    FunctionSig::parameter_count(original_sig),
                );
                let range = FunctionSig::returns(original_sig);
                for ret_ in rt::values(range.begin(), range.end()) {
                    SignatureBuilder::<CanonicalSig, CanonicalValueType>::add_return(
                        &raw mut builder.base,
                        canonicalize_value_type(ret_),
                    );
                }
                let range_2 = FunctionSig::parameters(original_sig);
                for param in rt::values(range_2.begin(), range_2.end()) {
                    SignatureBuilder::<CanonicalSig, CanonicalValueType>::add_param(
                        &raw mut builder.base,
                        canonicalize_value_type(param),
                    );
                }
                let index = CanonicalTypeIndex {
                    base: TypeIndex { index: canonical_recgroup_start.base.index.wrapping_add(offset_in_recgroup) },
                };
                return CanonicalType::new(
                    CanonicalSigBuilder::get(&raw const builder, index),
                    supertype,
                    type_.is_final,
                    type_.is_shared,
                );
            }
            TypeDefinition::STRUCT => {
                let original_type = *type_.struct_type();
                let mut builder = BuilderImpl::<CanonicalStructType, CanonicalValueType, Zone>::new(
                    &raw mut (*this).zone,
                    StructTypeBase::field_count(original_type as *const StructTypeBase),
                    StructTypeBase::is_descriptor(original_type as *const StructTypeBase),
                    StructTypeBase::is_shared(original_type as *const StructTypeBase),
                );
                let mut i: u32 = 0;
                while i < StructTypeBase::field_count(original_type as *const StructTypeBase) {
                    BuilderImpl::<CanonicalStructType, CanonicalValueType, Zone>::add_field(
                        &raw mut builder,
                        canonicalize_value_type(StructType::field(original_type, i)),
                        StructTypeBase::mutability(original_type as *const StructTypeBase, i),
                        StructTypeBase::field_offset(original_type as *const StructTypeBase, i),
                    );
                    i += 1;
                }
                BuilderImpl::<CanonicalStructType, CanonicalValueType, Zone>::set_total_fields_size(
                    &raw mut builder,
                    StructTypeBase::total_fields_size(original_type as *const StructTypeBase),
                );
                return CanonicalType::with_type_canonical_struct_type(
                    BuilderImpl::<CanonicalStructType, CanonicalValueType, Zone>::build(
                        &raw mut builder,
                        ComputeOffsets::UseProvidedOffsets,
                    ),
                    supertype,
                    canonicalize_type_index(type_.descriptor),
                    canonicalize_type_index(type_.describes),
                    type_.is_final,
                    type_.is_shared,
                );
            }
            TypeDefinition::ARRAY => {
                let element_type: CanonicalValueType = canonicalize_value_type((**type_.array_type()).element_type());
                let array_type = Zone::make::<CanonicalArrayType>(
                    &raw mut (*this).zone,
                    CanonicalArrayType::new(element_type, (**type_.array_type()).base.mutability(), type_.is_shared),
                );
                return CanonicalType::with_type(array_type, supertype, type_.is_final, type_.is_shared);
            }
            TypeDefinition::CONT => {
                let canonical_index: CanonicalTypeIndex =
                    canonicalize_type_index((**type_.cont_type()).contfun_typeindex());
                let canonical_cont =
                    Zone::make::<CanonicalContType>(&raw mut (*this).zone, CanonicalContType::new(canonical_index));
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
    pub unsafe fn find_canonical_group(this: *const Self, group: *const CanonicalGroup) -> CanonicalTypeIndex {
        // Groups of size 0 do not make sense here; groups of size 1 should use
        // {CanonicalSingletonGroup} (see below).
        let it = UnorderedSetCanonicalGroup::find(&raw const (*this).canonical_groups, group);
        if eq_hash_const_iterator::<CanonicalGroup, CanonicalGroup>(
            it,
            UnorderedSetCanonicalGroup::end(&raw const (*this).canonical_groups),
        ) {
            CanonicalTypeIndex::invalid()
        } else {
            (*it.arrow()).first
        }
    }

    /// Returns the canonical index of the given group if it already exists.
    pub unsafe fn find_canonical_group_canonical_singleton_group(
        this: *const Self,
        group: *const CanonicalSingletonGroup,
    ) -> CanonicalTypeIndex {
        let it = UnorderedSetCanonicalSingletonGroup::find(&raw const (*this).canonical_singleton_groups, group);
        const { assert!(MAX_CANONICAL_TYPES <= MAX_INT as usize) };
        if eq_hash_const_iterator::<CanonicalSingletonGroup, CanonicalSingletonGroup>(
            it,
            UnorderedSetCanonicalSingletonGroup::end(&raw const (*this).canonical_singleton_groups),
        ) {
            CanonicalTypeIndex::invalid()
        } else {
            (*it.arrow()).index
        }
    }

    pub unsafe fn estimate_current_memory_consumption(this: *const Self) -> usize {
        // The storage of the canonical group's types is accounted for via the
        // allocator below (which tracks the zone memory).
        let _mutex_guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex));
        let mut result = content_size::<CanonicalTypeIndex>(&raw const (*this).canonical_supertypes);
        result = result.wrapping_add(content_size_unordered_set::<CanonicalGroup, hash<CanonicalGroup>>(
            &raw const (*this).canonical_groups,
        ));
        result = result
            .wrapping_add(content_size_unordered_set::<CanonicalSingletonGroup, hash<CanonicalSingletonGroup>>(
                &raw const (*this).canonical_singleton_groups,
            ));
        // Note: the allocator also tracks zone allocations of `canonical_types`.
        result = result.wrapping_add(AccountingAllocator::get_current_memory_usage(&raw const (*this).allocator));
        if V8_FLAGS.trace_wasm_offheap_memory.to_bool() {
            print_f(c"TypeCanonicalizer: %zu\n".as_ptr(), rt::va!(result));
        }
        result
    }

    pub unsafe fn get_current_number_of_types(this: *const Self) -> usize {
        let _mutex_guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex));
        vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::size(&raw const (*this).canonical_supertypes)
    }
}

pub unsafe fn maybe_grow_rtts(
    isolate: *mut Isolate,
    mut old_rtts_raw: Tagged<WeakFixedArray>,
    id: CanonicalTypeIndex,
    allocation: AllocationType,
) -> MaybeDirectHandle<WeakFixedArray> {
    // The fast path is non-handlified.

    // This invocation's {id} may be the next invocation's {old_length}, and
    // the {old_length * 3} computation below must not overflow.
    const { assert!(MAX_CANONICAL_TYPES <= (MAX_INT / 3 - 1) as usize) };
    // Canonical types are zero-indexed.
    let length = id.base.index.wrapping_add(1);
    // Fast path: length is sufficient.
    let old_length =
        *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(old_rtts_raw.arrow() as *const FixedArrayBase));
    if old_length >= length {
        return MaybeDirectHandle::new();
    }
    // Allocate a bigger WeakFixedArray, growing exponentially.
    let new_length = (old_length.wrapping_mul(3) / 2).max(length);
    check_lt_2!(old_length, new_length, c"old_length < new_length");
    // Allocation can invalidate previous unhandled pointers.
    let old_rtts = DirectHandle::<WeakFixedArray>::with_object(old_rtts_raw, isolate);
    old_rtts_raw = <Tagged<WeakFixedArray>>::new();
    // We allocate the WeakFixedArray filled with undefined values, as we cannot
    // pass the cleared value in a handle (see https://crbug.com/364591622). We
    // overwrite the new entries via {memset_tagged} afterwards.
    let new_rtts = DirectHandle::<WeakFixedArray>::from_handle(WeakFixedArray::make_isolate(
        isolate,
        new_length,
        allocation,
        MaybeDirectHandle::<Object>::new(),
    ));
    <TaggedArrayBase<WeakFixedArray, MaybeObject>>::copy_elements::<CompressedMaybeObjectSlot>(
        isolate,
        new_rtts.deref(),
        0,
        old_rtts.deref(),
        0,
        old_length,
        DEFAULT_MODE,
    );
    memset_tagged_slot_base::<CompressedMaybeObjectSlot>(<TaggedArrayBase<WeakFixedArray, MaybeObject>>::raw_field_of_first_element::<CompressedMaybeObjectSlot, MainCage>(new_rtts.arrow().arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>).base.add(old_length).base, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_cleared_weak_value(cleared_value()), new_length.wrapping_sub(old_length) as usize);
    MaybeDirectHandle::from_direct_handle(new_rtts)
}

impl TypeCanonicalizer {
    pub unsafe fn prepare_for_canonical_type_id(isolate: *mut Isolate, id: CanonicalTypeIndex, shared: SharedFlag) {
        let mut new_rtts = DirectHandle::<WeakFixedArray>::new();
        if maybe_grow_rtts(isolate, Heap::wasm_canonical_rtts(Isolate::heap_mut(isolate)), id, AllocationType::Old)
            .to_handle(&raw mut new_rtts)
        {
            Heap::set_wasm_canonical_rtts_2(Isolate::heap_mut(isolate), new_rtts.deref());
        }
        if *SharedFlag::to_bool(&raw const shared) {
            // Another thread may cause shared GC while holding this mutex. We have to
            // use a safepoint-aware MutexGuard here, otherwise the GC might wait
            // forever on this blocked thread.
            rt::object!(
                mutex_guard = ParkedMutexGuard::construct(
                    Isolate::main_thread_local_isolate(isolate),
                    Isolate::wasm_shared_canonical_types_mutex(Isolate::shared_space_isolate(isolate))
                )
            );
            let mut new_shared_rtts = DirectHandle::<WeakFixedArray>::new();
            if maybe_grow_rtts(
                isolate,
                Heap::wasm_shared_canonical_rtts(Isolate::heap_mut(Isolate::shared_space_isolate(isolate))),
                id,
                AllocationType::SharedOld,
            )
            .to_handle(&raw mut new_shared_rtts)
            {
                Heap::set_wasm_shared_canonical_rtts_2(
                    Isolate::heap_mut(Isolate::shared_space_isolate(isolate)),
                    new_shared_rtts.deref(),
                );
            }
        }
    }

    pub unsafe fn clear_wasm_canonical_types_for_testing(isolate: *mut Isolate) {
        let roots = ReadOnlyRoots::from_isolate(isolate);
        Heap::set_wasm_canonical_rtts_2(
            Isolate::heap_mut(isolate),
            <Tagged<WeakFixedArray>>::from_tagged_read_only(roots.empty_weak_fixed_array()),
        );
        Heap::set_js_to_wasm_wrappers_2(
            Isolate::heap_mut(isolate),
            Heap::empty_protected_weak_fixed_array(Isolate::heap_mut(isolate)),
        );
    }

    pub unsafe fn is_shared(this: *const Self, index: CanonicalTypeIndex) -> SharedFlag {
        (*CanonicalTypeVector::index(&raw const (*this).canonical_types, index)).is_shared
    }

    pub unsafe fn has_descriptor(this: *const Self, index: CanonicalTypeIndex) -> bool {
        (*CanonicalTypeVector::index(&raw const (*this).canonical_types, index)).descriptor.base.valid()
    }

    pub unsafe fn is_descriptor(this: *const Self, index: CanonicalTypeIndex) -> bool {
        (*CanonicalTypeVector::index(&raw const (*this).canonical_types, index)).describes.base.valid()
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/wasm/canonical_types.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
