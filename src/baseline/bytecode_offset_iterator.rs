// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/baseline/bytecode-offset-iterator.cc, src/baseline/bytecode-offset-iterator.h

use std::ptr;
use crate::include::v8_maybe::Dtor;
use crate::lib::optional::optional;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vlq::vlq_decode_unsigned_str;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::FUNCTION_ENTRY_BYTECODE_OFFSET;
use crate::src::handles::handles::Handle;
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase, TrustedByteArray};
use crate::src::objects::tagged::Tagged;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOffsetIterator {
    pub mapping_table: Handle<TrustedByteArray>,
    pub data_start_address: *mut u8,
    pub data_length: u32,
    pub current_index: u32,
    pub current_pc_start_offset: usize,
    pub current_pc_end_offset: usize,
    pub current_bytecode_offset: i32,
    pub bytecode_handle_storage: Tagged<BytecodeArray>,
    pub bytecode_iterator: BytecodeArrayIterator,
    pub local_heap: *mut LocalHeap,
    pub no_gc: optional<DisallowGarbageCollection>,
}

impl BytecodeOffsetIterator {
    #[inline]
    pub unsafe fn advance(this: *mut Self) {
        rt::dcheck!(!Self::done(this));
        (*this).current_pc_start_offset = (*this).current_pc_end_offset;
        let v = Self::read_position(this) as usize;
        (*this).current_pc_end_offset = (*this).current_pc_end_offset.wrapping_add(v);
        (*this).current_bytecode_offset = BytecodeArrayIterator::current_offset(&raw const (*this).bytecode_iterator);
        BytecodeArrayIterator::advance(&raw mut (*this).bytecode_iterator);
    }

    #[inline]
    pub unsafe fn advance_to_bytecode_offset(this: *mut Self, bytecode_offset: i32) {
        while Self::current_bytecode_offset(this) < bytecode_offset {
            Self::advance(this);
        }
        rt::dcheck!(bytecode_offset == Self::current_bytecode_offset(this));
    }

    #[inline]
    pub unsafe fn advance_to_pc_offset(this: *mut Self, pc_offset: usize) {
        // The caller bounds pc_offset to instruction_size, which is rounded up to
        // METADATA_ALIGNMENT past the last table-mapped PC. Advance() only guards
        // against walking past done() under DCHECK, so check done() here in release
        // builds too -- otherwise an offset in the alignment padding over-reads the
        // table.
        while !Self::done(this) && Self::current_pc_end_offset(this) < pc_offset {
            Self::advance(this);
        }
        rt::dcheck!(pc_offset > Self::current_pc_start_offset(this));
        rt::dcheck!(pc_offset <= Self::current_pc_end_offset(this));
    }

    /// For this iterator, done() means that it is not safe to Advance().
    /// Values are cached, so reads are always allowed.
    #[inline]
    pub unsafe fn done(this: *const Self) -> bool { (*this).current_index >= (*this).data_length }

    #[inline]
    pub unsafe fn current_pc_start_offset(this: *const Self) -> usize { (*this).current_pc_start_offset }

    #[inline]
    pub unsafe fn current_pc_end_offset(this: *const Self) -> usize { (*this).current_pc_end_offset }

    #[inline]
    pub unsafe fn current_bytecode_offset(this: *const Self) -> i32 { (*this).current_bytecode_offset }

    #[inline]
    pub unsafe fn update_pointers_callback(iterator: *mut rt::c_void) { Self::update_pointers(iterator as *mut Self); }

    #[inline]
    pub unsafe fn read_position(this: *mut Self) -> u32 {
        vlq_decode_unsigned_str((*this).data_start_address, &raw mut (*this).current_index as *mut i32)
    }
}

impl rt::Destroy for BytecodeOffsetIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeOffsetIterator) { BytecodeOffsetIterator::destroy(this) }
}

impl BytecodeOffsetIterator {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(
        this: *mut Self,
        mapping_table: Handle<TrustedByteArray>,
        bytecodes: Handle<BytecodeArray>,
    ) {
        (*this).mapping_table = mapping_table;
        (*this).data_start_address = PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(
            (*this).mapping_table.arrow().arrow()
                as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>,
        );
        (*this).data_length = *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
            (*this).mapping_table.arrow().arrow() as *const TrustedFixedArrayBase,
        ));
        (*this).current_index = 0;
        (*this).bytecode_handle_storage = Tagged::new();
        BytecodeArrayIterator::construct(&raw mut (*this).bytecode_iterator, bytecodes, 0);
        (*this).local_heap = LocalHeap::current();
        (*this).no_gc = optional::new();
        LocalHeap::add_gc_epilogue_callback(
            (*this).local_heap,
            Some(Self::update_pointers_callback),
            this as *mut rt::c_void,
            GCCallbacksInSafepoint::ALL,
        );
        Self::initialize(this);
    }

    /// Non-handlified version for use when no GC can happen.
    pub unsafe fn construct_tagged(
        this: *mut Self,
        mapping_table: Tagged<TrustedByteArray>,
        bytecodes: Tagged<BytecodeArray>,
    ) {
        (*this).mapping_table = Handle::new();
        (*this).data_start_address = PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(
            mapping_table.arrow() as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>,
        );
        (*this).data_length = *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
            mapping_table.arrow() as *const TrustedFixedArrayBase,
        ));
        (*this).current_index = 0;
        (*this).bytecode_handle_storage = bytecodes;
        BytecodeArrayIterator::construct(
            &raw mut (*this).bytecode_iterator,
            Handle::with_location(&raw mut (*this).bytecode_handle_storage as *mut usize),
            0,
        );
        (*this).local_heap = ptr::null_mut();
        (*this).no_gc = optional::new();
        optional::emplace_0_3(&raw mut (*this).no_gc);
        Self::initialize(this);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).local_heap.is_null() {
            LocalHeap::remove_gc_epilogue_callback(
                (*this).local_heap,
                Some(Self::update_pointers_callback),
                this as *mut rt::c_void,
            );
        }
        BytecodeArrayIterator::destroy(&raw mut (*this).bytecode_iterator);
    }
}

rt::forward!(BytecodeOffsetIterator as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl BytecodeOffsetIterator {
    pub unsafe fn initialize(this: *mut Self) {
        // Initialize values for the prologue.
        // The first recorded position is at the start of the first bytecode.
        (*this).current_pc_start_offset = 0;
        (*this).current_pc_end_offset = Self::read_position(this) as usize;
        (*this).current_bytecode_offset = FUNCTION_ENTRY_BYTECODE_OFFSET;
    }

    pub unsafe fn update_pointers(this: *mut Self) {
        rt::dcheck!(!(*this).mapping_table.base.is_null());
        (*this).data_start_address = PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(
            (*this).mapping_table.arrow().arrow()
                as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>,
        );
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/baseline/bytecode_offset_iterator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
