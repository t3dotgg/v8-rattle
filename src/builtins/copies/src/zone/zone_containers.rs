// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-containers.h

use crate::src::base::logging::V8_Fatal;
use crate::src::base::memcopy::MemCopy;
use crate::src::builtins::copies::lib::initializer_list::initializer_list_CodeAssemblerVariable_ptr;
use crate::src::builtins::copies::src::base::intrusive_set::IntrusiveSet_Variable_fc91;
use crate::src::builtins::copies::src::compiler::turboshaft::variable_reducer::VariableReducer_9797_GetActiveLoopVariablesIndex;
use crate::src::compiler::code_assembler::CodeAssemblerVariable;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::internal_ZoneVector_Variable_8b273;

// A drop-in replacement for std::vector that uses a Zone for its allocations,
// and (contrary to a std::vector subclass with custom allocator) gives us
// precise control over its implementation and performance characteristics.
//
// When working on this code, keep the following rules of thumb in mind:
// - Everything between {data_} and {end_} (exclusive) is a live instance of T.
//   When writing to these slots, use the {CopyingOverwrite} or
//   {MovingOverwrite} helpers.
// - Everything between {end_} (inclusive) and {capacity_} (exclusive) is
//   considered uninitialized memory. When writing to these slots, use the
//   {CopyToNewStorage} or {MoveToNewStorage} helpers. Obviously, also use
//   these helpers to initialize slots in newly allocated backing stores.
// - When shrinking, call ~T on all slots between the new and the old position
//   of {end_} to maintain the above invariant. Also call ~T on all slots in
//   discarded backing stores.
// - The interface offered by {ZoneVector} should be a subset of
//   {std::vector}'s API, so that calling code doesn't need to be aware of
//   ZoneVector's implementation details and can assume standard C++ behavior.
//   (It's okay if we don't support everything that std::vector supports; we
//   can fill such gaps when use cases arise.)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVector_CodeAssemblerVariable_ptr {
    pub zone_: *mut Zone,
    pub data_: *mut *mut CodeAssemblerVariable,
    pub end_: *mut *mut CodeAssemblerVariable,
    pub capacity_: *mut *mut CodeAssemblerVariable,
}

impl ZoneVector_CodeAssemblerVariable_ptr {
    // Constructs a new vector and fills it with {size} elements, each
    // constructed via the default constructor.
    #[inline]
    pub unsafe fn new(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::AllocateArray_115d(zone, size)
            } else {
                std::ptr::null_mut::<*mut CodeAssemblerVariable>()
            },
            end_: std::ptr::null_mut::<*mut CodeAssemblerVariable>(),
            capacity_: std::ptr::null_mut::<*mut CodeAssemblerVariable>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::emplace_at(&raw mut this, p);
            p = p.add(1);
        }
        this
    }

    // Constructs a new vector and fills it with the contents of the given
    // initializer list.
    #[inline]
    pub unsafe fn new_initializer_list_CodeAssemblerVariable_ptr(
        list: initializer_list_CodeAssemblerVariable_ptr,
        zone: *mut Zone,
    ) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: std::ptr::null_mut::<*mut CodeAssemblerVariable>(),
            end_: std::ptr::null_mut::<*mut CodeAssemblerVariable>(),
            capacity_: std::ptr::null_mut::<*mut CodeAssemblerVariable>(),
        };
        let size: usize = list.size();
        if size > 0 {
            this.data_ = Zone::AllocateArray_115d(zone, size);
            Self::CopyToNewStorage(&raw mut this, this.data_, list.begin(), list.end());
        } else {
            this.data_ = std::ptr::null_mut::<*mut CodeAssemblerVariable>();
        }
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        this
    }

    // Constructs a new vector and fills it with the contents of the range
    // [first, last).
    #[inline]
    pub unsafe fn new_4a5d(
        mut first: *const *mut CodeAssemblerVariable,
        last: *const *mut CodeAssemblerVariable,
        zone: *mut Zone,
    ) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: std::ptr::null_mut::<*mut CodeAssemblerVariable>(),
            end_: std::ptr::null_mut::<*mut CodeAssemblerVariable>(),
            capacity_: std::ptr::null_mut::<*mut CodeAssemblerVariable>(),
        };
        let size = rt::ptr_diff(last, first) as usize;
        this.data_ = if size > 0 {
            Zone::AllocateArray_115d(zone, size)
        } else {
            std::ptr::null_mut::<*mut CodeAssemblerVariable>()
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::emplace_at_CodeAssemblerVariable_ptr_ref(&raw mut this, p, *first);
            first = first.add(1);
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).data_) as usize }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).capacity_, (*this).data_) as usize }

    #[inline]
    pub unsafe fn at(this: *const Self, pos: usize) -> *const *mut CodeAssemblerVariable { (*this).data_.add(pos) }

    #[inline]
    pub unsafe fn op_index(this: *const Self, pos: usize) -> *const *mut CodeAssemblerVariable { Self::at(this, pos) }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const *mut CodeAssemblerVariable { (*this).data_ }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut CodeAssemblerVariable { (*this).end_ }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> *const *mut CodeAssemblerVariable { (*this).end_ }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, value: *mut *mut CodeAssemblerVariable) {
        Self::emplace_back_CodeAssemblerVariable_ptr(this, value);
    }

    #[inline]
    pub unsafe fn emplace_back_CodeAssemblerVariable_ptr(
        this: *mut Self,
        args: *mut *mut CodeAssemblerVariable,
    ) -> *mut *mut CodeAssemblerVariable {
        Self::EnsureOneMoreCapacity(this);
        let ptr: *mut *mut CodeAssemblerVariable = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, *args);
        ptr
    }

    #[inline]
    pub unsafe fn insert_ffd5(
        this: *mut Self,
        pos: *const *mut CodeAssemblerVariable,
        first: *const *mut CodeAssemblerVariable,
        last: *const *mut CodeAssemblerVariable,
    ) -> *mut *mut CodeAssemblerVariable {
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position: *mut *mut CodeAssemblerVariable =
            Self::PrepareForInsertion(this, pos, count, &raw mut assignable);
        MemCopy(
            position as *mut rt::c_void,
            first as *const rt::c_void,
            count.wrapping_mul(size_of::<*mut CodeAssemblerVariable>()),
        );
        position
    }

    pub const kMinCapacity: usize = 2;

    #[inline]
    pub unsafe fn NewCapacity(this: *mut Self, minimum: usize) -> usize {
        // We can ignore possible overflow here: on 32-bit platforms, if the
        // multiplication overflows, there's no better way to handle it than
        // relying on the "new_capacity < minimum" check; in particular, a
        // saturating multiplication would make no sense. On 64-bit platforms,
        // overflow is effectively impossible anyway.
        let new_capacity: usize =
            if (*this).data_ == (*this).capacity_ { Self::kMinCapacity } else { Self::capacity(this).wrapping_mul(2) };
        if new_capacity < minimum { minimum } else { new_capacity }
    }

    #[inline(always)]
    pub unsafe fn EnsureOneMoreCapacity(this: *mut Self) {
        if (*this).end_ < (*this).capacity_ {
            return;
        }
        Self::Grow(this, Self::capacity(this).wrapping_add(1));
    }

    #[inline(always)]
    pub unsafe fn CopyToNewStorage(
        this: *mut Self,
        dst: *mut *mut CodeAssemblerVariable,
        src: *const *mut CodeAssemblerVariable,
        src_end: *const *mut CodeAssemblerVariable,
    ) {
        MemCopy(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<*mut CodeAssemblerVariable>()),
        );
    }

    #[inline(always)]
    pub unsafe fn MoveToNewStorage(
        this: *mut Self,
        dst: *mut *mut CodeAssemblerVariable,
        src: *mut *mut CodeAssemblerVariable,
        src_end: *const *mut CodeAssemblerVariable,
    ) {
        MemCopy(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<*mut CodeAssemblerVariable>()),
        );
    }

    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::AllocateArray_115d((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage(this, (*this).data_, old_data, old_end);
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }

    #[inline]
    pub unsafe fn PrepareForInsertion(
        this: *mut Self,
        pos: *const *mut CodeAssemblerVariable,
        count: usize,
        assignable: *mut usize,
    ) -> *mut *mut CodeAssemblerVariable {
        rt::check!(
            usize::MAX.wrapping_sub(Self::size(this)) >= count,
            V8_Fatal,
            c"std::numeric_limits<size_t>::max() - size() >= count"
        );
        let index = rt::ptr_diff(pos, (*this).data_) as usize;
        let to_shift = rt::ptr_diff(Self::end(this), pos) as usize;
        if Self::capacity(this) < Self::size(this).wrapping_add(count) {
            *assignable = 0;
            let old_data = (*this).data_;
            let old_end = (*this).end_;
            let old_size = Self::size(this);
            let new_capacity = Self::NewCapacity(this, old_size.wrapping_add(count));
            (*this).data_ = Zone::AllocateArray_115d((*this).zone_, new_capacity);
            (*this).end_ = (*this).data_.add(old_size).add(count);
            if !old_data.is_null() {
                Self::MoveToNewStorage(this, (*this).data_, old_data, pos);
                Self::MoveToNewStorage(
                    this,
                    (*this).data_.add(index).add(count),
                    pos as *mut *mut CodeAssemblerVariable,
                    old_end,
                );
            }
            (*this).capacity_ = (*this).data_.add(new_capacity);
        } else {
            // There are two interesting cases: we're inserting more elements
            // than we're shifting (top), or the other way round (bottom).
            //
            // Old: [ABCDEFGHIJ___________]
            //       <--used--><--empty-->
            //
            // Case 1: index=7, count=8, to_shift=3
            // New: [ABCDEFGaaacccccHIJ___]
            //              <-><------>
            //               ↑    ↑ to be in-place constructed
            //               ↑
            //               assignable_slots
            //
            // Case 2: index=3, count=3, to_shift=7
            // New: [ABCaaaDEFGHIJ________]
            //          <-----><->
            //             ↑    ↑ to be in-place constructed
            //             ↑
            //             This range can be assigned. We report the first 3
            //             as {assignable_slots} to the caller, and use the other 4
            //             in the loop below.
            // Observe that the number of old elements that are moved to the
            // new end by in-place construction always equals {assignable_slots}.
            let assignable_slots: usize = to_shift.min(count);
            *assignable = assignable_slots;
            if to_shift > 0 {
                rt::memmove(
                    pos.add(count) as *mut rt::c_void,
                    pos as *const rt::c_void,
                    to_shift.wrapping_mul(size_of::<*mut CodeAssemblerVariable>()),
                );
            }
            (*this).end_ = (*this).end_.add(count);
            return (*this).data_.add(index);
        }
        (*this).data_.add(index)
    }

    #[inline]
    pub unsafe fn emplace_at(this: *mut Self, target: *mut *mut CodeAssemblerVariable) {
        rt::new_at(target, std::ptr::null_mut::<CodeAssemblerVariable>());
    }

    #[inline]
    pub unsafe fn emplace_at_CodeAssemblerVariable_ptr_ref(
        this: *mut Self,
        target: *mut *mut CodeAssemblerVariable,
        args: *mut CodeAssemblerVariable,
    ) {
        rt::new_at(target, args);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneIntrusiveSet_Variable_3d75 {
    pub base: IntrusiveSet_Variable_fc91,
}

impl ZoneIntrusiveSet_Variable_3d75 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        index_functor: VariableReducer_9797_GetActiveLoopVariablesIndex,
    ) {
        IntrusiveSet_Variable_fc91::ctor(
            this as *mut IntrusiveSet_Variable_fc91,
            &mut internal_ZoneVector_Variable_8b273::new(zone),
            index_functor,
        );
    }
}
