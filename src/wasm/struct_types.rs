// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/struct-types.h

use std::marker::PhantomData;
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
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypeBase {
    pub field_count: u16,
    pub is_descriptor: bool,
    pub is_shared: SharedFlag,
    pub field_offsets: Ptr<u32>,
    pub reps: Ptr<ValueTypeBase>,
    pub mutabilities: Ptr<bool>,
}
const _: () = assert!(V8_MAX_WASM_STRUCT_FIELDS < u16::MAX as usize);

/// For incrementally building StructTypes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuilderImpl<Subclass, ValueTypeSubclass, SignatureStorageOrZone> {
    pub storage: Ptr<SignatureStorageOrZone>,
    pub field_count: u32,
    pub is_descriptor: bool,
    pub is_shared: SharedFlag,
    pub cursor: u32,
    pub field_offsets: Ptr<u32>,
    pub buffer: Ptr<ValueTypeSubclass>,
    pub mutabilities: Ptr<bool>,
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
    pub unsafe fn new(storage: Ptr<Zone>, field_count: u32, is_descriptor: bool, is_shared: SharedFlag) -> Self {
        let mut this = Self {
            storage,
            field_count,
            is_descriptor,
            is_shared,
            cursor: 0,
            field_offsets: Ptr::null(),
            buffer: Ptr::null(),
            mutabilities: Ptr::null(),
            _of: PhantomData,
        };
        this.field_offsets = storage.allocate_array::<u32>(this.field_count as usize);
        this.buffer = storage.allocate_array::<ValueTypeSubclass>(field_count as i32 as usize);
        this.mutabilities = storage.allocate_array::<bool>(field_count as i32 as usize);
        this
    }

    #[inline]
    pub unsafe fn set_total_fields_size(&self, size: u32) {
        if self.field_count == 0 {
            // DCHECK_EQ(!v8_flags.wasm_merged_descriptors && is_descriptor_ ? kTaggedSize : 0, size);
            return;
        }
        *self.field_offsets.offset(self.field_count.wrapping_sub(1) as isize).m() = size;
    }

    #[inline]
    pub unsafe fn build(&self, compute_offsets: ComputeOffsets) -> Ptr<Subclass>
    where
        Subclass: New<ValueTypeSubclass>,
    {
        // DCHECK_EQ(cursor, field_count);
        let result = self.storage.make(<Subclass as New<ValueTypeSubclass>>::new(
            self.field_count,
            self.field_offsets,
            self.buffer,
            self.mutabilities,
            self.is_descriptor,
            self.is_shared,
        ));
        if matches!(compute_offsets, ComputeOffsets::ComputeOffsets) {
            result.cast::<StructTypeBase>().initialize_offsets();
        }
        result
    }
}

impl<Subclass: Copy, ValueTypeSubclass: Copy, SignatureStorageOrZone: Copy>
    BuilderImpl<Subclass, ValueTypeSubclass, SignatureStorageOrZone>
{
    #[inline]
    pub unsafe fn add_field(&self, type_: ValueTypeSubclass, mutability: bool, offset: u32) {
        // DCHECK_LT(cursor, field_count);
        if self.cursor > 0 {
            *self.field_offsets.offset(self.cursor.wrapping_sub(1) as isize).m() = offset;
        } else {
            // offset == 0 could mean that we'll compute the offsets later,
            // or that this is the first field's offset being copied over from
            // another struct type.
            // DCHECK(offset == 0 || (!v8_flags.wasm_merged_descriptors && is_descriptor && offset == TAGGED_SIZE));
        }
        *self.mutabilities.offset(self.cursor as isize).m() = mutability;
        *self
            .buffer
            .offset({
                let v = self.cursor;
                self.m().cursor = v.wrapping_add(1);
                v
            } as isize)
            .m() = type_;
    }
}

impl StructTypeBase {
    #[inline]
    pub unsafe fn new(
        field_count: u32,
        field_offsets: Ptr<u32>,
        reps: Ptr<ValueTypeBase>,
        mutabilities: Ptr<bool>,
        is_descriptor: bool,
        is_shared: SharedFlag,
    ) -> Self {
        rt::dcheck!(field_count as usize <= V8_MAX_WASM_STRUCT_FIELDS);
        Self { field_count: field_count as u16, is_descriptor, is_shared, field_offsets, reps, mutabilities }
    }

    #[inline]
    pub unsafe fn is_descriptor(&self) -> bool { self.is_descriptor }

    pub unsafe fn is_descriptor_raw(p0: *const Self) -> bool { (*p0).is_descriptor() }

    #[inline]
    pub unsafe fn is_shared(&self) -> SharedFlag { self.is_shared }

    #[inline]
    pub unsafe fn field_count(&self) -> u32 { self.field_count as u32 }

    pub unsafe fn field_count_raw(p0: *const Self) -> u32 { (*p0).field_count() }

    #[inline]
    // DCHECK_LT(index, field_count);
    pub unsafe fn field(&self, index: u32) -> ValueTypeBase { *self.reps.offset(index as isize) }

    pub unsafe fn field_raw(p0: *const Self, p1: u32) -> ValueTypeBase { (*p0).field(p1) }

    #[inline]
    // DCHECK_LT(index, field_count);
    pub unsafe fn mutability(&self, index: u32) -> bool { *self.mutabilities.offset(index as isize) }

    #[inline]
    pub unsafe fn mutabilities(&self) -> iterator_range<Ptr<bool>> {
        iterator_range::with_begin(self.mutabilities, self.mutabilities.offset(self.field_count as isize))
    }

    /// Returns the offset of this field in the runtime representation of the
    /// object, from the start of the object fields (disregarding the object
    /// header).
    #[inline]
    pub unsafe fn field_offset(&self, index: u32) -> u32 {
        rt::dcheck!(index < self.field_count());
        if index == 0 {
            if V8_FLAGS.wasm_merged_descriptors.to_value() {
                return 0;
            }
            return if self.is_descriptor() { TAGGED_SIZE } else { 0i32 } as u32;
        }
        // DCHECK(offsets_initialized);
        *self.field_offsets.offset((index - 1) as isize)
    }

    pub unsafe fn field_offset_raw(p0: *const Self, p1: u32) -> u32 { (*p0).field_offset(p1) }

    #[inline]
    pub unsafe fn total_fields_size(&self) -> u32 {
        if self.field_count() == 0 {
            if V8_FLAGS.wasm_merged_descriptors.to_value() {
                return 0;
            }
            return if self.is_descriptor() { TAGGED_SIZE } else { 0i32 } as u32;
        }
        *self.field_offsets.offset(self.field_count().wrapping_sub(1) as isize)
    }

    #[inline]
    pub unsafe fn align(&self, offset: u32, alignment: u32, is_shared: SharedFlag) -> u32 {
        round_up_value_u32(
            offset,
            alignment.min(if *is_shared.to_ref() { DOUBLE_SIZE } else { TAGGED_SIZE } as u32) as isize,
        )
    }

    #[inline]
    pub unsafe fn initialize_offsets(&self) {
        if self.field_count() == 0 {
            return;
        }
        // DCHECK(!offsets_initialized);
        if self.is_descriptor() && *self.is_shared().to_ref() {
            // TODO(42204563, 403372470): Implement shared custom descriptors and
            // update the offset calculation for the first field.
            unimplemented!();
        }
        let mut offset: u32 = 0;
        if !V8_FLAGS.wasm_merged_descriptors.to_value() && self.is_descriptor() {
            // Non-merged descriptors reserve a slot.
            offset = TAGGED_SIZE as u32;
        }
        offset = offset.wrapping_add(self.field(0).value_kind_size() as u32);
        // Optimization: we track the last gap that was introduced by alignment,
        // and place any sufficiently-small fields in it.
        // It's important that the algorithm that assigns offsets to fields is
        // subtyping-safe, i.e. two lists of fields with a common prefix must
        // always compute the same offsets for the fields in this common prefix.
        let mut gap_position: u32 = 0;
        let mut gap_size: u32 = 0;
        let mut i: u32 = 1;
        while i < self.field_count() {
            'next: {
                let field_size = self.field(i).value_kind_size() as u32;
                if field_size <= gap_size {
                    let aligned_gap = self.align(gap_position, field_size, self.is_shared());
                    let gap_before = aligned_gap.wrapping_sub(gap_position);
                    let aligned_gap_size = gap_size.wrapping_sub(gap_before);
                    if field_size <= aligned_gap_size {
                        *self.field_offsets.offset(i.wrapping_sub(1) as isize).m() = aligned_gap;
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
                offset = self.align(offset, field_size, self.is_shared());
                let gap = offset.wrapping_sub(old_offset);
                if gap > gap_size {
                    gap_size = gap;
                    gap_position = old_offset;
                }
                *self.field_offsets.offset(i.wrapping_sub(1) as isize).m() = offset;
                offset = offset.wrapping_add(field_size);
            }
            i += 1;
        }
        offset = round_up_value_u32(offset, TAGGED_SIZE as isize);
        *self.field_offsets.offset(self.field_count().wrapping_sub(1) as isize).m() = offset;
    }

    /// Determines whether the static type meets the prerequisites for testing
    /// whether the first field's runtime value is a JS prototype.
    #[inline]
    pub unsafe fn first_field_can_be_prototype(&self) -> bool {
        self.is_descriptor
            && self.field_count > 0
            && !*self.mutabilities.add(0)
            && self.reps.add(0).is_reference_to(generic_kind::EXTERN)
    }
}

pub trait New<T>: Sized {
    unsafe fn new(
        field_count: u32,
        field_offsets: Ptr<u32>,
        reps: Ptr<T>,
        mutabilities: Ptr<bool>,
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

rt::derives!(StructType, base: StructTypeBase);

impl StructType {
    #[inline]
    pub unsafe fn new(
        field_count: u32,
        field_offsets: Ptr<u32>,
        reps: Ptr<ValueType>,
        mutabilities: Ptr<bool>,
        is_descriptor: bool,
        is_shared: SharedFlag,
    ) -> Self {
        Self {
            base: StructTypeBase::new(field_count, field_offsets, reps.cast(), mutabilities, is_descriptor, is_shared),
        }
    }

    #[inline]
    pub unsafe fn field(&self, index: u32) -> ValueType { ValueType { base: StructTypeBase::field(self, index) } }

    #[inline]
    pub unsafe fn fields(&self) -> iterator_range<Ptr<ValueType>> {
        let cast_reps = self.reps.cast::<ValueType>();
        iterator_range::with_begin(cast_reps, cast_reps.offset(self.field_count as isize))
    }
}

rt::forward!(StructType as New<ValueType>: new(field_count: u32, field_offsets: Ptr<u32>, reps: Ptr<ValueType>, mutabilities: Ptr<bool>, is_descriptor: bool, is_shared: SharedFlag) -> Self = Self::new);

/// Canonicalized type indices.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalStructType {
    pub base: StructTypeBase,
}

rt::derives!(CanonicalStructType, base: StructTypeBase);

impl CanonicalStructType {
    #[inline]
    pub unsafe fn new(
        field_count: u32,
        field_offsets: Ptr<u32>,
        reps: Ptr<CanonicalValueType>,
        mutabilities: Ptr<bool>,
        is_descriptor: bool,
        is_shared: SharedFlag,
    ) -> Self {
        Self {
            base: StructTypeBase::new(field_count, field_offsets, reps.cast(), mutabilities, is_descriptor, is_shared),
        }
    }

    #[inline]
    pub unsafe fn field(&self, index: u32) -> CanonicalValueType {
        CanonicalValueType { base: StructTypeBase::field(self, index) }
    }

    #[inline]
    pub unsafe fn fields(&self) -> iterator_range<Ptr<CanonicalValueType>> {
        let cast_reps = self.reps.cast::<CanonicalValueType>();
        iterator_range::with_begin(cast_reps, cast_reps.offset(self.field_count as isize))
    }
}

rt::forward!(CanonicalStructType as New<CanonicalValueType>: new(field_count: u32, field_offsets: Ptr<u32>, reps: Ptr<CanonicalValueType>, mutabilities: Ptr<bool>, is_descriptor: bool, is_shared: SharedFlag) -> Self = Self::new);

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

rt::derives!(ArrayType, base: ArrayTypeBase);

impl ArrayType {
    #[inline]
    pub unsafe fn new(rep: ValueType, mutability: bool, is_shared: SharedFlag) -> Self {
        Self { base: ArrayTypeBase::new(mutability, is_shared), rep }
    }

    #[inline]
    pub unsafe fn element_type(self) -> ValueType { self.rep }

    /// Only for the ModuleDecoder, to finish populating the type.
    #[inline]
    pub unsafe fn element_type_writable_ptr(&self) -> Ptr<ValueType> { self.rep.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalArrayType {
    pub base: ArrayTypeBase,
    pub rep: CanonicalValueType,
}

rt::derives!(CanonicalArrayType, base: ArrayTypeBase);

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
