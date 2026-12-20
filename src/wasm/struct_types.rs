// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/struct-types.h

use std::marker::PhantomData;
use std::ptr;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::unimplemented;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::globals::{DOUBLE_SIZE, TAGGED_SIZE};
use crate::src::copies::base::macros::round_up_value_u32;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::wasm::value_type::{
    CanonicalTypeIndex, CanonicalValueType, ModuleTypeIndex, ValueType, ValueTypeBase, generic_kind,
};
use crate::src::wasm::wasm_limits::V8_MAX_WASM_STRUCT_FIELDS;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypeBase {
    pub field_count: u16,
    pub is_descriptor: bool,
    pub is_shared: SharedFlag,
    pub field_offsets: *mut u32,
    pub reps: *const ValueTypeBase,
    pub mutabilities: *const bool,
}
const _: () = assert!(V8_MAX_WASM_STRUCT_FIELDS < u16::MAX as usize);

/// For incrementally building StructTypes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuilderImpl<Subclass, ValueTypeSubclass, SignatureStorageOrZone> {
    pub storage: *mut SignatureStorageOrZone,
    pub field_count: u32,
    pub is_descriptor: bool,
    pub is_shared: SharedFlag,
    pub cursor: u32,
    pub field_offsets: *mut u32,
    pub buffer: *mut ValueTypeSubclass,
    pub mutabilities: *mut bool,
    pub _of: PhantomData<Subclass>,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ComputeOffsets {
    ComputeOffsets = 1,
    UseProvidedOffsets = 0,
}

impl<Subclass: Copy, ValueTypeSubclass: Copy> BuilderImpl<Subclass, ValueTypeSubclass, Zone> {
    #[inline]
    pub unsafe fn new(storage: *mut Zone, field_count: u32, is_descriptor: bool, is_shared: SharedFlag) -> Self {
        let mut this = Self {
            storage,
            field_count,
            is_descriptor,
            is_shared,
            cursor: 0,
            field_offsets: ptr::null_mut(),
            buffer: ptr::null_mut(),
            mutabilities: ptr::null_mut(),
            _of: PhantomData,
        };
        this.field_offsets = Zone::allocate_array::<u32>(storage, this.field_count as usize);
        this.buffer = Zone::allocate_array::<ValueTypeSubclass>(storage, field_count as i32 as usize);
        this.mutabilities = Zone::allocate_array::<bool>(storage, field_count as i32 as usize);
        this
    }

    #[inline]
    pub unsafe fn set_total_fields_size(this: *mut Self, size: u32) {
        if (*this).field_count == 0 {
            // DCHECK_EQ(!v8_flags.wasm_merged_descriptors && is_descriptor_ ? kTaggedSize : 0, size);
            return;
        }
        *(*this).field_offsets.offset((*this).field_count.wrapping_sub(1) as isize) = size;
    }

    #[inline]
    pub unsafe fn build(this: *mut Self, compute_offsets: ComputeOffsets) -> *mut Subclass
    where
        Subclass: New<ValueTypeSubclass>,
    {
        // DCHECK_EQ(cursor, field_count);
        let result = Zone::make(
            (*this).storage,
            <Subclass as New<ValueTypeSubclass>>::new(
                (*this).field_count,
                (*this).field_offsets,
                (*this).buffer,
                (*this).mutabilities,
                (*this).is_descriptor,
                (*this).is_shared,
            ),
        );
        if matches!(compute_offsets, ComputeOffsets::ComputeOffsets) {
            StructTypeBase::initialize_offsets(result as *mut StructTypeBase);
        }
        result
    }
}

impl<Subclass: Copy, ValueTypeSubclass: Copy, SignatureStorageOrZone: Copy>
    BuilderImpl<Subclass, ValueTypeSubclass, SignatureStorageOrZone>
{
    #[inline]
    pub unsafe fn add_field(this: *mut Self, type_: ValueTypeSubclass, mutability: bool, offset: u32) {
        // DCHECK_LT(cursor, field_count);
        if (*this).cursor > 0 {
            *(*this).field_offsets.offset((*this).cursor.wrapping_sub(1) as isize) = offset;
        } else {
            // offset == 0 could mean that we'll compute the offsets later,
            // or that this is the first field's offset being copied over from
            // another struct type.
            // DCHECK(offset == 0 || (!v8_flags.wasm_merged_descriptors && is_descriptor && offset == TAGGED_SIZE));
        }
        *(*this).mutabilities.offset((*this).cursor as isize) = mutability;
        *(*this).buffer.offset({
            let v = (*this).cursor;
            (*this).cursor = v.wrapping_add(1);
            v
        } as isize) = type_;
    }
}

impl StructTypeBase {
    #[inline]
    pub unsafe fn new(
        field_count: u32,
        field_offsets: *mut u32,
        reps: *const ValueTypeBase,
        mutabilities: *const bool,
        is_descriptor: bool,
        is_shared: SharedFlag,
    ) -> Self {
        rt::dcheck!(field_count as usize <= V8_MAX_WASM_STRUCT_FIELDS);
        Self { field_count: field_count as u16, is_descriptor, is_shared, field_offsets, reps, mutabilities }
    }

    #[inline]
    pub unsafe fn is_descriptor(this: *const Self) -> bool { (*this).is_descriptor }

    #[inline]
    pub unsafe fn is_shared(this: *const Self) -> SharedFlag { (*this).is_shared }

    #[inline]
    pub unsafe fn field_count(this: *const Self) -> u32 { (*this).field_count as u32 }

    #[inline]
    // DCHECK_LT(index, field_count);
    pub unsafe fn field(this: *const Self, index: u32) -> ValueTypeBase { *(*this).reps.offset(index as isize) }

    #[inline]
    // DCHECK_LT(index, field_count);
    pub unsafe fn mutability(this: *const Self, index: u32) -> bool { *(*this).mutabilities.offset(index as isize) }

    #[inline]
    pub unsafe fn mutabilities(this: *const Self) -> iterator_range<*const bool> {
        iterator_range::with_begin((*this).mutabilities, (*this).mutabilities.offset((*this).field_count as isize))
    }

    /// Returns the offset of this field in the runtime representation of the
    /// object, from the start of the object fields (disregarding the object
    /// header).
    #[inline]
    pub unsafe fn field_offset(this: *const Self, index: u32) -> u32 {
        rt::dcheck!(index < Self::field_count(this));
        if index == 0 {
            if V8_FLAGS.wasm_merged_descriptors.to_value() {
                return 0;
            }
            return if Self::is_descriptor(this) { TAGGED_SIZE } else { 0i32 } as u32;
        }
        // DCHECK(offsets_initialized);
        *(*this).field_offsets.offset((index - 1) as isize)
    }

    #[inline]
    pub unsafe fn total_fields_size(this: *const Self) -> u32 {
        if Self::field_count(this) == 0 {
            if V8_FLAGS.wasm_merged_descriptors.to_value() {
                return 0;
            }
            return if Self::is_descriptor(this) { TAGGED_SIZE } else { 0i32 } as u32;
        }
        *(*this).field_offsets.offset(Self::field_count(this).wrapping_sub(1) as isize)
    }

    #[inline]
    pub unsafe fn align(this: *mut Self, offset: u32, alignment: u32, is_shared: SharedFlag) -> u32 {
        round_up_value_u32(
            offset,
            alignment.min(if *SharedFlag::to_ref(&raw const is_shared) { DOUBLE_SIZE } else { TAGGED_SIZE } as u32)
                as isize,
        )
    }

    #[inline]
    pub unsafe fn initialize_offsets(this: *mut Self) {
        if Self::field_count(this) == 0 {
            return;
        }
        // DCHECK(!offsets_initialized);
        if Self::is_descriptor(this) && *SharedFlag::to_ref(&Self::is_shared(this)) {
            // TODO(42204563, 403372470): Implement shared custom descriptors and
            // update the offset calculation for the first field.
            unimplemented!();
        }
        let mut offset: u32 = 0;
        if !V8_FLAGS.wasm_merged_descriptors.to_value() && Self::is_descriptor(this) {
            // Non-merged descriptors reserve a slot.
            offset = TAGGED_SIZE as u32;
        }
        offset = offset.wrapping_add(Self::field(this, 0).value_kind_size() as u32);
        // Optimization: we track the last gap that was introduced by alignment,
        // and place any sufficiently-small fields in it.
        // It's important that the algorithm that assigns offsets to fields is
        // subtyping-safe, i.e. two lists of fields with a common prefix must
        // always compute the same offsets for the fields in this common prefix.
        let mut gap_position: u32 = 0;
        let mut gap_size: u32 = 0;
        let mut i: u32 = 1;
        while i < Self::field_count(this) {
            'next: {
                let field_size = Self::field(this, i).value_kind_size() as u32;
                if field_size <= gap_size {
                    let aligned_gap = Self::align(this, gap_position, field_size, Self::is_shared(this));
                    let gap_before = aligned_gap.wrapping_sub(gap_position);
                    let aligned_gap_size = gap_size.wrapping_sub(gap_before);
                    if field_size <= aligned_gap_size {
                        *(*this).field_offsets.offset(i.wrapping_sub(1) as isize) = aligned_gap;
                        let gap_after = aligned_gap_size.wrapping_sub(field_size);
                        if gap_before > gap_after {
                            // Keep old {gap_position}.
                            gap_size = gap_before;
                        } else {
                            gap_position = aligned_gap.wrapping_add(field_size);
                            gap_size = gap_after;
                        }
                        // Successfully placed the field in the gap.
                        break 'next;
                    }
                }
                let old_offset = offset;
                offset = Self::align(this, offset, field_size, Self::is_shared(this));
                let gap = offset.wrapping_sub(old_offset);
                if gap > gap_size {
                    gap_size = gap;
                    gap_position = old_offset;
                }
                *(*this).field_offsets.offset(i.wrapping_sub(1) as isize) = offset;
                offset = offset.wrapping_add(field_size);
            }
            i += 1;
        }
        offset = round_up_value_u32(offset, TAGGED_SIZE as isize);
        *(*this).field_offsets.offset(Self::field_count(this).wrapping_sub(1) as isize) = offset;
    }

    /// Determines whether the static type meets the prerequisites for testing
    /// whether the first field's runtime value is a JS prototype.
    #[inline]
    pub unsafe fn first_field_can_be_prototype(this: *const Self) -> bool {
        (*this).is_descriptor
            && (*this).field_count > 0
            && !*(*this).mutabilities.add(0)
            && (*(*this).reps.add(0)).is_reference_to(generic_kind::EXTERN)
    }
}

pub trait New<T>: Sized {
    unsafe fn new(
        field_count: u32,
        field_offsets: *mut u32,
        reps: *const T,
        mutabilities: *const bool,
        is_descriptor: bool,
        is_shared: SharedFlag,
    ) -> Self;
}

/// Module-relative type indices.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructType {
    pub base: StructTypeBase,
}

impl StructType {
    #[inline]
    pub unsafe fn new(
        field_count: u32,
        field_offsets: *mut u32,
        reps: *const ValueType,
        mutabilities: *const bool,
        is_descriptor: bool,
        is_shared: SharedFlag,
    ) -> Self {
        Self {
            base: StructTypeBase::new(
                field_count,
                field_offsets,
                reps as *const ValueTypeBase,
                mutabilities,
                is_descriptor,
                is_shared,
            ),
        }
    }

    #[inline]
    pub unsafe fn field(this: *const Self, index: u32) -> ValueType {
        ValueType { base: StructTypeBase::field(this as *const StructTypeBase, index) }
    }

    #[inline]
    pub unsafe fn fields(this: *const Self) -> iterator_range<*const ValueType> {
        let cast_reps = (*this).base.reps as *const ValueType;
        iterator_range::with_begin(cast_reps, cast_reps.offset((*this).base.field_count as isize))
    }
}

rt::forward!(StructType as New<ValueType>: new(field_count: u32, field_offsets: *mut u32, reps: *const ValueType, mutabilities: *const bool, is_descriptor: bool, is_shared: SharedFlag) -> Self = Self::new);

/// Canonicalized type indices.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalStructType {
    pub base: StructTypeBase,
}

impl CanonicalStructType {
    #[inline]
    pub unsafe fn new(
        field_count: u32,
        field_offsets: *mut u32,
        reps: *const CanonicalValueType,
        mutabilities: *const bool,
        is_descriptor: bool,
        is_shared: SharedFlag,
    ) -> Self {
        Self {
            base: StructTypeBase::new(
                field_count,
                field_offsets,
                reps as *const ValueTypeBase,
                mutabilities,
                is_descriptor,
                is_shared,
            ),
        }
    }

    #[inline]
    pub unsafe fn field(this: *const Self, index: u32) -> CanonicalValueType {
        CanonicalValueType { base: StructTypeBase::field(this as *const StructTypeBase, index) }
    }

    #[inline]
    pub unsafe fn fields(this: *const Self) -> iterator_range<*const CanonicalValueType> {
        let cast_reps = (*this).base.reps as *const CanonicalValueType;
        iterator_range::with_begin(cast_reps, cast_reps.offset((*this).base.field_count as isize))
    }
}

rt::forward!(CanonicalStructType as New<CanonicalValueType>: new(field_count: u32, field_offsets: *mut u32, reps: *const CanonicalValueType, mutabilities: *const bool, is_descriptor: bool, is_shared: SharedFlag) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTypeBase {
    pub mutability: bool,
    pub is_shared: SharedFlag,
}

impl ArrayTypeBase {
    #[inline]
    pub unsafe fn new(mutability: bool, is_shared: SharedFlag) -> Self { Self { mutability, is_shared } }

    #[inline]
    pub unsafe fn mutability(self) -> bool { self.mutability }

    #[inline]
    pub unsafe fn is_shared(self) -> SharedFlag { self.is_shared }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayType {
    pub base: ArrayTypeBase,
    pub rep: ValueType,
}

impl ArrayType {
    #[inline]
    pub unsafe fn new(rep: ValueType, mutability: bool, is_shared: SharedFlag) -> Self {
        Self { base: ArrayTypeBase::new(mutability, is_shared), rep }
    }

    #[inline]
    pub unsafe fn element_type(self) -> ValueType { self.rep }

    /// Only for the ModuleDecoder, to finish populating the type.
    #[inline]
    pub unsafe fn element_type_writable_ptr(this: *mut Self) -> *mut ValueType { &raw mut (*this).rep }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalArrayType {
    pub base: ArrayTypeBase,
    pub rep: CanonicalValueType,
}

impl CanonicalArrayType {
    #[inline]
    pub unsafe fn new(rep: CanonicalValueType, mutability: bool, is_shared: SharedFlag) -> Self {
        Self { base: ArrayTypeBase::new(mutability, is_shared), rep }
    }

    #[inline]
    pub unsafe fn element_type(self) -> CanonicalValueType { self.rep }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContType {
    /// TODO(jkummerow): Consider storing a HeapType instead.
    pub index: ModuleTypeIndex,
}

impl ContType {
    #[inline]
    pub unsafe fn new(idx: ModuleTypeIndex) -> Self { Self { index: idx } }

    #[inline]
    pub unsafe fn contfun_typeindex(self) -> ModuleTypeIndex { self.index }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalContType {
    pub index: CanonicalTypeIndex,
}

impl CanonicalContType {
    #[inline]
    pub unsafe fn new(idx: CanonicalTypeIndex) -> Self { Self { index: idx } }

    #[inline]
    pub unsafe fn contfun_typeindex(self) -> CanonicalTypeIndex { self.index }
}
