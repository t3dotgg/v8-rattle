// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/struct-types.h

use crate::src::base::logging::{FatalNoSecurityImpact, kUnimplementedCodeMessage};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::globals::{kDoubleSize, kTaggedSize};
use crate::src::copies::base::iterator::{
    iterator_range_const_CanonicalValueType_ptr, iterator_range_const_ValueType_ptr, iterator_range_const_bool_ptr,
};
use crate::src::copies::base::macros::RoundUp_u32;
use crate::src::flags::flags::v8_flags;
use crate::src::wasm::value_type::{
    CanonicalTypeIndex, CanonicalValueType, ModuleTypeIndex, ValueType, ValueTypeBase, generic_kind,
};
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypeBase {
    pub field_count_: u16,
    pub is_descriptor_: bool,
    pub is_shared_: SharedFlag,
    pub field_offsets_: *mut u32,
    pub reps_: *const ValueTypeBase,
    pub mutabilities_: *const bool,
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
        Self {
            field_count_: field_count as u16,
            is_descriptor_: is_descriptor,
            is_shared_: is_shared,
            field_offsets_: field_offsets,
            reps_: reps,
            mutabilities_: mutabilities,
        }
    }

    #[inline]
    pub unsafe fn is_descriptor(this: *const Self) -> bool { (*this).is_descriptor_ }

    #[inline]
    pub unsafe fn is_shared(this: *const Self) -> SharedFlag { (*this).is_shared_ }

    #[inline]
    pub unsafe fn field_count(this: *const Self) -> u32 { (*this).field_count_ as u32 }

    #[inline]
    pub unsafe fn field(this: *const Self, index: u32) -> ValueTypeBase { *(*this).reps_.offset(index as isize) }

    #[inline]
    pub unsafe fn mutability(this: *const Self, index: u32) -> bool { *(*this).mutabilities_.offset(index as isize) }

    #[inline]
    pub unsafe fn mutabilities(this: *const Self) -> iterator_range_const_bool_ptr {
        iterator_range_const_bool_ptr::new(
            (*this).mutabilities_,
            (*this).mutabilities_.offset((*this).field_count_ as isize),
        )
    }

    // Returns the offset of this field in the runtime representation of the
    // object, from the start of the object fields (disregarding the object
    // header).
    #[inline]
    pub unsafe fn field_offset(this: *const Self, index: u32) -> u32 {
        if index == 0 {
            if (*v8_flags.p()).wasm_merged_descriptors.to_bool() {
                return 0;
            }
            return if Self::is_descriptor(this) { kTaggedSize } else { 0i32 } as u32;
        }
        *(*this).field_offsets_.offset(index.wrapping_sub(1) as isize)
    }

    #[inline]
    pub unsafe fn total_fields_size(this: *const Self) -> u32 {
        if Self::field_count(this) == 0 {
            if (*v8_flags.p()).wasm_merged_descriptors.to_bool() {
                return 0;
            }
            return if Self::is_descriptor(this) { kTaggedSize } else { 0i32 } as u32;
        }
        *(*this).field_offsets_.offset(Self::field_count(this).wrapping_sub(1) as isize)
    }

    #[inline]
    pub unsafe fn Align(this: *mut Self, offset: u32, alignment: u32, is_shared: SharedFlag) -> u32 {
        RoundUp_u32(
            offset,
            alignment.min(if *SharedFlag::to_bool_ref(&raw const is_shared) { kDoubleSize } else { kTaggedSize } as u32)
                as isize,
        )
    }

    #[inline]
    pub unsafe fn InitializeOffsets(this: *mut Self) {
        if Self::field_count(this) == 0 {
            return;
        }
        if Self::is_descriptor(this) && *SharedFlag::to_bool_ref(&Self::is_shared(this)) {
            FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
        }
        let mut offset: u32 = 0;
        if !(*v8_flags.p()).wasm_merged_descriptors.to_bool() && Self::is_descriptor(this) {
            // Non-merged descriptors reserve a slot.
            offset = kTaggedSize as u32;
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
                    let aligned_gap = Self::Align(this, gap_position, field_size, Self::is_shared(this));
                    let gap_before: u32 = aligned_gap.wrapping_sub(gap_position);
                    let aligned_gap_size: u32 = gap_size.wrapping_sub(gap_before);
                    if field_size <= aligned_gap_size {
                        *(*this).field_offsets_.offset(i.wrapping_sub(1) as isize) = aligned_gap;
                        let gap_after: u32 = aligned_gap_size.wrapping_sub(field_size);
                        if gap_before > gap_after {
                            // Keep old {gap_position}.
                            gap_size = gap_before;
                        } else {
                            gap_position = aligned_gap.wrapping_add(field_size);
                            gap_size = gap_after;
                        }
                        break 'next;
                    }
                }
                let old_offset = offset;
                offset = Self::Align(this, offset, field_size, Self::is_shared(this));
                let gap: u32 = offset.wrapping_sub(old_offset);
                if gap > gap_size {
                    gap_size = gap;
                    gap_position = old_offset;
                }
                *(*this).field_offsets_.offset(i.wrapping_sub(1) as isize) = offset;
                offset = offset.wrapping_add(field_size);
            }
            i = i.wrapping_add(1);
        }
        offset = RoundUp_u32(offset, kTaggedSize as isize);
        *(*this).field_offsets_.offset(Self::field_count(this).wrapping_sub(1) as isize) = offset;
    }

    // Determines whether the static type meets the prerequisites for testing
    // whether the first field's runtime value is a JS prototype.
    #[inline]
    pub unsafe fn first_field_can_be_prototype(this: *const Self) -> bool {
        (*this).is_descriptor_
            && (*this).field_count_ > 0
            && !*(*this).mutabilities_.add(0)
            && (*(*this).reps_.add(0)).is_reference_to(generic_kind::kExtern)
    }
}

// For incrementally building StructTypes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypeBase_BuilderImpl_6254 {
    pub storage_: *mut Zone,
    pub field_count_: u32,
    pub is_descriptor_: bool,
    pub is_shared_: SharedFlag,
    pub cursor_: u32,
    pub field_offsets_: *mut u32,
    pub buffer_: *mut CanonicalValueType,
    pub mutabilities_: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypeBase_BuilderImpl_StructType_ValueType_Zone {
    pub storage_: *mut Zone,
    pub field_count_: u32,
    pub is_descriptor_: bool,
    pub is_shared_: SharedFlag,
    pub cursor_: u32,
    pub field_offsets_: *mut u32,
    pub buffer_: *mut ValueType,
    pub mutabilities_: *mut bool,
}

pub type StructTypeBase_BuilderImpl_6254_ComputeOffsets = bool;
impl StructTypeBase_BuilderImpl_6254 {
    pub const kComputeOffsets: StructTypeBase_BuilderImpl_6254_ComputeOffsets = true;
    pub const kUseProvidedOffsets: StructTypeBase_BuilderImpl_6254_ComputeOffsets = false;
}

pub type StructTypeBase_BuilderImpl_StructType_ValueType_Zone_ComputeOffsets = bool;
impl StructTypeBase_BuilderImpl_StructType_ValueType_Zone {
    pub const kComputeOffsets: StructTypeBase_BuilderImpl_StructType_ValueType_Zone_ComputeOffsets = true;
    pub const kUseProvidedOffsets: StructTypeBase_BuilderImpl_StructType_ValueType_Zone_ComputeOffsets = false;
}

impl StructTypeBase_BuilderImpl_6254 {
    #[inline]
    pub unsafe fn new(storage: *mut Zone, field_count: u32, is_descriptor: bool, is_shared: SharedFlag) -> Self {
        let mut this = Self {
            storage_: storage,
            field_count_: field_count,
            is_descriptor_: is_descriptor,
            is_shared_: is_shared,
            cursor_: 0,
            field_offsets_: std::ptr::null_mut::<u32>(),
            buffer_: std::ptr::null_mut::<CanonicalValueType>(),
            mutabilities_: std::ptr::null_mut::<bool>(),
        };
        this.field_offsets_ = Zone::AllocateArray_u32_u32_array(storage, this.field_count_ as usize);
        this.buffer_ = Zone::AllocateArray_ce2b(storage, field_count as i32 as usize);
        this.mutabilities_ = Zone::AllocateArray_bool_bool_array(storage, field_count as i32 as usize);
        this
    }
}

impl StructTypeBase_BuilderImpl_StructType_ValueType_Zone {
    #[inline]
    pub unsafe fn new(storage: *mut Zone, field_count: u32, is_descriptor: bool, is_shared: SharedFlag) -> Self {
        let mut this = Self {
            storage_: storage,
            field_count_: field_count,
            is_descriptor_: is_descriptor,
            is_shared_: is_shared,
            cursor_: 0,
            field_offsets_: std::ptr::null_mut::<u32>(),
            buffer_: std::ptr::null_mut::<ValueType>(),
            mutabilities_: std::ptr::null_mut::<bool>(),
        };
        this.field_offsets_ = Zone::AllocateArray_u32_u32_array(storage, this.field_count_ as usize);
        this.buffer_ = Zone::AllocateArray_ValueType_ValueType_array(storage, field_count as i32 as usize);
        this.mutabilities_ = Zone::AllocateArray_bool_bool_array(storage, field_count as i32 as usize);
        this
    }
}

impl StructTypeBase_BuilderImpl_6254 {
    #[inline]
    pub unsafe fn AddField(this: *mut Self, type_: CanonicalValueType, mutability: bool, offset: u32) {
        if (*this).cursor_ > 0 {
            *(*this).field_offsets_.offset((*this).cursor_.wrapping_sub(1) as isize) = offset;
        }
        *(*this).mutabilities_.offset((*this).cursor_ as isize) = mutability;
        *(*this).buffer_.offset({
            let v_1 = (*this).cursor_;
            (*this).cursor_ = v_1.wrapping_add(1);
            v_1
        } as isize) = type_;
    }
}

impl StructTypeBase_BuilderImpl_StructType_ValueType_Zone {
    #[inline]
    pub unsafe fn AddField(this: *mut Self, type_: ValueType, mutability: bool, offset: u32) {
        if (*this).cursor_ > 0 {
            *(*this).field_offsets_.offset((*this).cursor_.wrapping_sub(1) as isize) = offset;
        }
        *(*this).mutabilities_.offset((*this).cursor_ as isize) = mutability;
        *(*this).buffer_.offset({
            let v_1 = (*this).cursor_;
            (*this).cursor_ = v_1.wrapping_add(1);
            v_1
        } as isize) = type_;
    }
}

impl StructTypeBase_BuilderImpl_6254 {
    #[inline]
    pub unsafe fn set_total_fields_size(this: *mut Self, size: u32) {
        if (*this).field_count_ == 0 {
            return;
        }
        *(*this).field_offsets_.offset((*this).field_count_.wrapping_sub(1) as isize) = size;
    }

    #[inline]
    pub unsafe fn Build(
        this: *mut Self,
        compute_offsets: StructTypeBase_BuilderImpl_6254_ComputeOffsets,
    ) -> *mut CanonicalStructType {
        let result = Zone::New_da3c(
            (*this).storage_,
            &raw const (*this).field_count_,
            &raw mut (*this).field_offsets_,
            &raw const (*this).buffer_,
            &raw const (*this).mutabilities_,
            &raw const (*this).is_descriptor_,
            &raw const (*this).is_shared_,
        );
        if compute_offsets == Self::kComputeOffsets {
            StructTypeBase::InitializeOffsets(result as *mut StructTypeBase);
        }
        result
    }
}

impl StructTypeBase_BuilderImpl_StructType_ValueType_Zone {
    #[inline]
    pub unsafe fn Build(
        this: *mut Self,
        compute_offsets: StructTypeBase_BuilderImpl_StructType_ValueType_Zone_ComputeOffsets,
    ) -> *mut StructType {
        let result = Zone::New_StructType_90dc(
            (*this).storage_,
            &raw const (*this).field_count_,
            &raw mut (*this).field_offsets_,
            &raw const (*this).buffer_,
            &raw const (*this).mutabilities_,
            &raw const (*this).is_descriptor_,
            &raw const (*this).is_shared_,
        );
        if compute_offsets == Self::kComputeOffsets {
            StructTypeBase::InitializeOffsets(result as *mut StructTypeBase);
        }
        result
    }
}

// Module-relative type indices.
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
    pub unsafe fn fields(this: *const Self) -> iterator_range_const_ValueType_ptr {
        let cast_reps = (*this).base.reps_ as *const ValueType;
        iterator_range_const_ValueType_ptr::new(cast_reps, cast_reps.offset((*this).base.field_count_ as isize))
    }
}

// Canonicalized type indices.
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
    pub unsafe fn fields(this: *const Self) -> iterator_range_const_CanonicalValueType_ptr {
        let cast_reps = (*this).base.reps_ as *const CanonicalValueType;
        iterator_range_const_CanonicalValueType_ptr::new(
            cast_reps,
            cast_reps.offset((*this).base.field_count_ as isize),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTypeBase {
    pub mutability_: bool,
    pub is_shared_: SharedFlag,
}

impl ArrayTypeBase {
    #[inline]
    pub unsafe fn new(mutability: bool, is_shared: SharedFlag) -> Self {
        Self { mutability_: mutability, is_shared_: is_shared }
    }

    #[inline]
    pub unsafe fn mutability(self) -> bool { self.mutability_ }

    #[inline]
    pub unsafe fn is_shared(self) -> SharedFlag { self.is_shared_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayType {
    pub base: ArrayTypeBase,
    pub rep_: ValueType,
}

impl ArrayType {
    #[inline]
    pub unsafe fn new(rep: ValueType, mutability: bool, is_shared: SharedFlag) -> Self {
        Self { base: ArrayTypeBase::new(mutability, is_shared), rep_: rep }
    }

    #[inline]
    pub unsafe fn element_type(self) -> ValueType { self.rep_ }

    // Only for the ModuleDecoder, to finish populating the type.
    #[inline]
    pub unsafe fn element_type_writable_ptr(this: *mut Self) -> *mut ValueType { &raw mut (*this).rep_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalArrayType {
    pub base: ArrayTypeBase,
    pub rep_: CanonicalValueType,
}

impl CanonicalArrayType {
    #[inline]
    pub unsafe fn new(rep: CanonicalValueType, mutability: bool, is_shared: SharedFlag) -> Self {
        Self { base: ArrayTypeBase::new(mutability, is_shared), rep_: rep }
    }

    #[inline]
    pub unsafe fn element_type(self) -> CanonicalValueType { self.rep_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContType {
    // TODO(jkummerow): Consider storing a HeapType instead.
    pub index_: ModuleTypeIndex,
}

impl ContType {
    #[inline]
    pub unsafe fn new(idx: ModuleTypeIndex) -> Self { Self { index_: idx } }

    #[inline]
    pub unsafe fn contfun_typeindex(self) -> ModuleTypeIndex { self.index_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalContType {
    pub index_: CanonicalTypeIndex,
}

impl CanonicalContType {
    #[inline]
    pub unsafe fn new(idx: CanonicalTypeIndex) -> Self { Self { index_: idx } }

    #[inline]
    pub unsafe fn contfun_typeindex(self) -> CanonicalTypeIndex { self.index_ }
}
