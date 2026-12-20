// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/baseline/bytecode-offset-iterator.cc, src/baseline/bytecode-offset-iterator.h

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vlq::VLQDecodeUnsigned_u8_ptr;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::kFunctionEntryBytecodeOffset;
use crate::src::handles::handles::Handle;
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase_TrustedByteArray_4388, TrustedByteArray};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};

impl BytecodeOffsetIterator {
    pub unsafe fn ctor(this: *mut Self, mapping_table: Handle<TrustedByteArray>, bytecodes: Handle<BytecodeArray>) {
        (*this).mapping_table_ = mapping_table;
        (*this).data_start_address_ = PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
            (*this).mapping_table_.internal_op_arrow_const_e867b().op_arrow()
                as *mut PrimitiveArrayBase_TrustedByteArray_4388,
        );
        (*this).data_length_ =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                (*this).mapping_table_.internal_op_arrow_const_e867b().op_arrow() as *const TrustedFixedArrayBase,
            ));
        (*this).current_index_ = 0;
        (*this).bytecode_handle_storage_ = internal_Tagged_c3d49::<BytecodeArray, Tagged_HeapObject>::new();
        BytecodeArrayIterator::ctor(&raw mut (*this).bytecode_iterator_, bytecodes, 0);
        (*this).local_heap_ = LocalHeap::Current();
        (*this).no_gc_ = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        LocalHeap::AddGCEpilogueCallback(
            (*this).local_heap_,
            Some(Self::UpdatePointersCallback),
            this as *mut rt::c_void,
            GCCallbacksInSafepoint::kAll,
        );
        Self::Initialize(this);
    }

    /// Non-handlified version for use when no GC can happen.
    pub unsafe fn ctor_Tagged_TrustedByteArray(
        this: *mut Self,
        mapping_table: internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
        bytecodes: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
    ) {
        (*this).mapping_table_ = Handle::<TrustedByteArray>::new();
        (*this).data_start_address_ = PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
            mapping_table.op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388,
        );
        (*this).data_length_ = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut TrustedFixedArrayBase::ulength(mapping_table.op_arrow() as *const TrustedFixedArrayBase),
        );
        (*this).current_index_ = 0;
        (*this).bytecode_handle_storage_ = bytecodes;
        BytecodeArrayIterator::ctor(
            &raw mut (*this).bytecode_iterator_,
            Handle::<BytecodeArray>::new_usize_ptr(&raw mut (*this).bytecode_handle_storage_ as *mut usize),
            0,
        );
        (*this).local_heap_ = std::ptr::null_mut::<LocalHeap>();
        (*this).no_gc_ = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_emplace_0_467_6147a(
            &raw mut (*this).no_gc_,
        );
        Self::Initialize(this);
    }

    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).local_heap_.is_null() {
            LocalHeap::RemoveGCEpilogueCallback(
                (*this).local_heap_,
                Some(Self::UpdatePointersCallback),
                this as *mut rt::c_void,
            );
        }
        BytecodeArrayIterator::dtor(&raw mut (*this).bytecode_iterator_);
    }

    pub unsafe fn Initialize(this: *mut Self) {
        // Initialize values for the prologue.
        // The first recorded position is at the start of the first bytecode.
        (*this).current_pc_start_offset_ = 0;
        (*this).current_pc_end_offset_ = Self::ReadPosition(this) as usize;
        (*this).current_bytecode_offset_ = kFunctionEntryBytecodeOffset;
    }

    pub unsafe fn UpdatePointers(this: *mut Self) {
        (*this).data_start_address_ = PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
            (*this).mapping_table_.internal_op_arrow_const_e867b().op_arrow()
                as *mut PrimitiveArrayBase_TrustedByteArray_4388,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOffsetIterator {
    pub mapping_table_: Handle<TrustedByteArray>,
    pub data_start_address_: *mut u8,
    pub data_length_: u32,
    pub current_index_: u32,
    pub current_pc_start_offset_: usize,
    pub current_pc_end_offset_: usize,
    pub current_bytecode_offset_: i32,
    pub bytecode_handle_storage_: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
    pub bytecode_iterator_: BytecodeArrayIterator,
    pub local_heap_: *mut LocalHeap,
    pub no_gc_: __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
}

impl rt::Destroy for BytecodeOffsetIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeOffsetIterator) { BytecodeOffsetIterator::dtor(this) }
}

impl BytecodeOffsetIterator {
    #[inline]
    pub unsafe fn Advance(this: *mut Self) {
        (*this).current_pc_start_offset_ = (*this).current_pc_end_offset_;
        let v_1 = Self::ReadPosition(this) as usize;
        (*this).current_pc_end_offset_ = (*this).current_pc_end_offset_.wrapping_add(v_1);
        (*this).current_bytecode_offset_ = BytecodeArrayIterator::current_offset(&raw const (*this).bytecode_iterator_);
        BytecodeArrayIterator::Advance(&raw mut (*this).bytecode_iterator_);
    }

    #[inline]
    pub unsafe fn AdvanceToBytecodeOffset(this: *mut Self, bytecode_offset: i32) {
        while Self::current_bytecode_offset(this) < bytecode_offset {
            Self::Advance(this);
        }
    }

    #[inline]
    pub unsafe fn AdvanceToPCOffset(this: *mut Self, pc_offset: usize) {
        // The caller bounds pc_offset to instruction_size, which is rounded up to
        // kMetadataAlignment past the last table-mapped PC. Advance() only guards
        // against walking past done() under DCHECK, so check done() here in release
        // builds too -- otherwise an offset in the alignment padding over-reads the
        // table.
        while !Self::done(this) && Self::current_pc_end_offset(this) < pc_offset {
            Self::Advance(this);
        }
    }

    /// For this iterator, done() means that it is not safe to Advance().
    /// Values are cached, so reads are always allowed.
    #[inline]
    pub unsafe fn done(this: *const Self) -> bool { (*this).current_index_ >= (*this).data_length_ }

    #[inline]
    pub unsafe fn current_pc_start_offset(this: *const Self) -> usize { (*this).current_pc_start_offset_ }

    #[inline]
    pub unsafe fn current_pc_end_offset(this: *const Self) -> usize { (*this).current_pc_end_offset_ }

    #[inline]
    pub unsafe fn current_bytecode_offset(this: *const Self) -> i32 { (*this).current_bytecode_offset_ }

    #[inline]
    pub unsafe fn UpdatePointersCallback(iterator: *mut rt::c_void) { Self::UpdatePointers(iterator as *mut Self); }

    #[inline]
    pub unsafe fn ReadPosition(this: *mut Self) -> u32 {
        VLQDecodeUnsigned_u8_ptr((*this).data_start_address_, &raw mut (*this).current_index_ as *mut i32)
    }
}
