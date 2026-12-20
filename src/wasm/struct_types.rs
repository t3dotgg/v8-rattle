// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/struct-types.h

use crate::opaque::SharedFlagTag;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::unimplemented;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{DOUBLE_SIZE, TAGGED_SIZE};
use crate::src::copies::base::macros::round_up_x_u32;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::wasm::value_type::{
    CanonicalTypeIndex, CanonicalValueType, ModuleTypeIndex, ValueType, ValueTypeBase, generic_kind,
};
use crate::src::wasm::wasm_limits::V8_MAX_WASM_STRUCT_FIELDS;
use crate::src::wasm::wasm_module::WasmModuleSignatureStorage;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypeBase {
    pub field_count: u16,
    pub is_descriptor: bool,
    pub is_shared: StrongAlias<SharedFlagTag, bool>,
    pub field_offsets: *mut u32,
    pub reps: *const ValueTypeBase,
    pub mutabilities: *const bool,
}
const _: () = assert!(V8_MAX_WASM_STRUCT_FIELDS < u16::MAX as usize);

/// For incrementally building StructTypes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypeBaseBuilderImpl<Subclass, ValueTypeSubclass, SignatureStorageOrZone> {
    pub storage: *mut SignatureStorageOrZone,
    pub field_count: u32,
    pub is_descriptor: bool,
    pub is_shared: StrongAlias<SharedFlagTag, bool>,
    pub cursor: u32,
    pub field_offsets: *mut u32,
    pub buffer: *mut ValueTypeSubclass,
    pub mutabilities: *mut bool,
    pub _of: std::marker::PhantomData<Subclass>,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ComputeOffsets {
    ComputeOffsets = 1,
    UseProvidedOffsets = 0,
}

impl<Subclass: Copy, ValueTypeSubclass: Copy> StructTypeBaseBuilderImpl<Subclass, ValueTypeSubclass, Zone> {
    #[inline]
    pub unsafe fn new(
        storage: *mut Zone,
        field_count: u32,
        is_descriptor: bool,
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> Self {
        let mut this = Self {
            storage,
            field_count,
            is_descriptor,
            is_shared,
            cursor: 0,
            field_offsets: std::ptr::null_mut::<u32>(),
            buffer: std::ptr::null_mut::<ValueTypeSubclass>(),
            mutabilities: std::ptr::null_mut::<bool>(),
            _of: std::marker::PhantomData,
        };
        this.field_offsets = Zone::allocate_array::<u32>(storage, this.field_count as usize);
        this.buffer = Zone::allocate_array::<ValueTypeSubclass>(storage, field_count as i32 as usize);
        this.mutabilities = Zone::allocate_array_2::<bool>(storage, field_count as i32 as usize);
        this
    }

    #[inline]
    pub unsafe fn set_total_fields_size(this: *mut Self, size: u32) {
        if (*this).field_count == 0 {
            return;
        }
        *(*this).field_offsets.offset((*this).field_count.wrapping_sub(1) as isize) = size;
    }

    #[inline]
    pub unsafe fn build(this: *mut Self, compute_offsets: ComputeOffsets) -> *mut Subclass
    where
        Subclass: New<ValueTypeSubclass>,
    {
        let result = Zone::make::<Subclass>(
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
    StructTypeBaseBuilderImpl<Subclass, ValueTypeSubclass, SignatureStorageOrZone>
{
    #[inline]
    pub unsafe fn add_field(this: *mut Self, type_: ValueTypeSubclass, mutability: bool, offset: u32) {
        if (*this).cursor > 0 {
            *(*this).field_offsets.offset((*this).cursor.wrapping_sub(1) as isize) = offset;
        } else {
            // offset == 0 could mean that we'll compute the offsets later,
            // or that this is the first field's offset being copied over from
            // another struct type.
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
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> Self {
        Self { field_count: field_count as u16, is_descriptor, is_shared, field_offsets, reps, mutabilities }
    }

    #[inline]
    pub unsafe fn is_descriptor(this: *const Self) -> bool { (*this).is_descriptor }

    #[inline]
    pub unsafe fn is_shared(this: *const Self) -> StrongAlias<SharedFlagTag, bool> { (*this).is_shared }

    #[inline]
    pub unsafe fn field_count(this: *const Self) -> u32 { (*this).field_count as u32 }

    #[inline]
    pub unsafe fn field(this: *const Self, index: u32) -> ValueTypeBase { *(*this).reps.offset(index as isize) }

    #[inline]
    pub unsafe fn mutability(this: *const Self, index: u32) -> bool { *(*this).mutabilities.offset(index as isize) }

    #[inline]
    pub unsafe fn mutabilities(this: *const Self) -> iterator_range<*const bool> {
        iterator_range::<*const bool>::with_begin(
            (*this).mutabilities,
            (*this).mutabilities.offset((*this).field_count as isize),
        )
    }

    /// Returns the offset of this field in the runtime representation of the
    /// object, from the start of the object fields (disregarding the object
    /// header).
    #[inline]
    pub unsafe fn field_offset(this: *const Self, index: u32) -> u32 {
        if index == 0 {
            if (*V8_FLAGS.p()).wasm_merged_descriptors.to_bool() {
                return 0;
            }
            return if Self::is_descriptor(this) { TAGGED_SIZE } else { 0i32 } as u32;
        }
        *(*this).field_offsets.offset((index - 1) as isize)
    }

    #[inline]
    pub unsafe fn total_fields_size(this: *const Self) -> u32 {
        if Self::field_count(this) == 0 {
            if (*V8_FLAGS.p()).wasm_merged_descriptors.to_bool() {
                return 0;
            }
            return if Self::is_descriptor(this) { TAGGED_SIZE } else { 0i32 } as u32;
        }
        *(*this).field_offsets.offset(Self::field_count(this).wrapping_sub(1) as isize)
    }

    #[inline]
    pub unsafe fn align(
        this: *mut Self,
        offset: u32,
        alignment: u32,
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> u32 {
        round_up_x_u32(
            offset,
            alignment.min(if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const is_shared) {
                DOUBLE_SIZE
            } else {
                TAGGED_SIZE
            } as u32) as isize,
        )
    }

    #[inline]
    pub unsafe fn initialize_offsets(this: *mut Self) {
        if Self::field_count(this) == 0 {
            return;
        }
        if Self::is_descriptor(this) && *StrongAlias::<SharedFlagTag, bool>::to_bool(&Self::is_shared(this)) {
            // TODO(42204563, 403372470): Implement shared custom descriptors and
            // update the offset calculation for the first field.
            unimplemented!();
        }
        let mut offset: u32 = 0;
        if !(*V8_FLAGS.p()).wasm_merged_descriptors.to_bool() && Self::is_descriptor(this) {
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
        offset = round_up_x_u32(offset, TAGGED_SIZE as isize);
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

pub type StructTypeBaseBuilderImplCanonicalStructType =
    StructTypeBaseBuilderImpl<CanonicalStructType, CanonicalValueType, Zone>;

pub type StructTypeBaseBuilderImplStructTypeZone = StructTypeBaseBuilderImpl<StructType, ValueType, Zone>;

pub type StructTypeBaseBuilderImplStructTypeWasmModuleSignatureStorage =
    StructTypeBaseBuilderImpl<StructType, ValueType, WasmModuleSignatureStorage>;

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
        is_shared: StrongAlias<SharedFlagTag, bool>,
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

pub trait New<T>: Sized {
    unsafe fn new(
        field_count: u32,
        field_offsets: *mut u32,
        reps: *const T,
        mutabilities: *const bool,
        is_descriptor: bool,
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> Self;
}

impl New<ValueType> for StructType {
    #[inline(always)]
    unsafe fn new(
        field_count: u32,
        field_offsets: *mut u32,
        reps: *const ValueType,
        mutabilities: *const bool,
        is_descriptor: bool,
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> Self {
        StructType::new(field_count, field_offsets, reps, mutabilities, is_descriptor, is_shared)
    }
}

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
        is_shared: StrongAlias<SharedFlagTag, bool>,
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

impl New<CanonicalValueType> for CanonicalStructType {
    #[inline(always)]
    unsafe fn new(
        field_count: u32,
        field_offsets: *mut u32,
        reps: *const CanonicalValueType,
        mutabilities: *const bool,
        is_descriptor: bool,
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> Self {
        CanonicalStructType::new(field_count, field_offsets, reps, mutabilities, is_descriptor, is_shared)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTypeBase {
    pub mutability: bool,
    pub is_shared: StrongAlias<SharedFlagTag, bool>,
}

impl ArrayTypeBase {
    #[inline]
    pub unsafe fn new(mutability: bool, is_shared: StrongAlias<SharedFlagTag, bool>) -> Self {
        Self { mutability, is_shared }
    }

    #[inline]
    pub unsafe fn mutability(self) -> bool { self.mutability }

    #[inline]
    pub unsafe fn is_shared(self) -> StrongAlias<SharedFlagTag, bool> { self.is_shared }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayType {
    pub base: ArrayTypeBase,
    pub rep: ValueType,
}

impl ArrayType {
    #[inline]
    pub unsafe fn new(rep: ValueType, mutability: bool, is_shared: StrongAlias<SharedFlagTag, bool>) -> Self {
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
    pub unsafe fn new(rep: CanonicalValueType, mutability: bool, is_shared: StrongAlias<SharedFlagTag, bool>) -> Self {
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
