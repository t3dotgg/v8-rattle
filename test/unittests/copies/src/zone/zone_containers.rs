// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-containers.h

use crate::lib::initializer_list::initializer_list;
use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::backend::instruction::RpoNumber;
use crate::src::wasm::wasm_module_builder::WasmModuleBuilder_RecGroup;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMap_ae9c, ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32, ZoneVector,
};
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::flat_hash_map_dae9;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_u32_Hash_u32_bae3;

/// A drop-in replacement for std::vector that uses a Zone for its allocations,
/// and (contrary to a std::vector subclass with custom allocator) gives us
/// precise control over its implementation and performance characteristics.
///
/// When working on this code, keep the following rules of thumb in mind:
/// - Everything between {data_} and {end_} (exclusive) is a live instance of T.
///   When writing to these slots, use the {CopyingOverwrite} or
///   {MovingOverwrite} helpers.
/// - Everything between {end_} (inclusive) and {capacity_} (exclusive) is
///   considered uninitialized memory. When writing to these slots, use the
///   {CopyToNewStorage} or {MoveToNewStorage} helpers. Obviously, also use
///   these helpers to initialize slots in newly allocated backing stores.
/// - When shrinking, call ~T on all slots between the new and the old position
///   of {end_} to maintain the above invariant. Also call ~T on all slots in
///   discarded backing stores.
/// - The interface offered by {ZoneVector} should be a subset of
///   {std::vector}'s API, so that calling code doesn't need to be aware of
///   ZoneVector's implementation details and can assume standard C++ behavior.
///   (It's okay if we don't support everything that std::vector supports; we
///   can fill such gaps when use cases arise.)
impl rt::Destroy for ZoneVector<CopyAssignable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneVector<CopyAssignable>) { ZoneVector::<CopyAssignable>::internal_dtor_43d6a(this) }
}

impl rt::Destroy for ZoneVector<MoveAssignable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneVector<MoveAssignable>) { ZoneVector::<MoveAssignable>::internal_dtor_250b5(this) }
}

impl rt::Destroy for ZoneVector<NotAssignable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneVector<NotAssignable>) { ZoneVector::<NotAssignable>::internal_dtor_73458(this) }
}

impl ZoneVector<CopyAssignable> {
    /// Constructs a new vector and fills it with {size} elements, each
    /// having the value {def}.
    #[inline]
    pub unsafe fn new_usize_CopyAssignable_Zone_ptr(size: usize, def: *mut CopyAssignable, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::internal_AllocateArray_usize_115_76b27::<CopyAssignable>(zone, size)
            } else {
                std::ptr::null_mut::<CopyAssignable>()
            },
            end_: std::ptr::null_mut::<CopyAssignable>(),
            capacity_: std::ptr::null_mut::<CopyAssignable>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::emplace_at_CopyAssignable_ptr(&raw mut this, p, def);
            p = p.add(1);
        }
        this
    }

    /// Constructs a new vector and fills it with the contents of the given
    /// initializer list.
    #[inline]
    pub unsafe fn new_initializer_list_CopyAssignable(list: initializer_list<CopyAssignable>, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: std::ptr::null_mut::<CopyAssignable>(),
            end_: std::ptr::null_mut::<CopyAssignable>(),
            capacity_: std::ptr::null_mut::<CopyAssignable>(),
        };
        let size = list.size();
        if size > 0 {
            this.data_ = Zone::internal_AllocateArray_usize_115_76b27::<CopyAssignable>(zone, size);
            Self::CopyToNewStorage_CopyAssignable_ptr_CopyAssignable_ptr_CopyAssig(
                &raw mut this,
                this.data_,
                list.begin(),
                list.end(),
            );
        } else {
            this.data_ = std::ptr::null_mut::<CopyAssignable>();
        }
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        this
    }

    #[inline]
    pub unsafe fn internal_ctor_ZoneVector_CopyAssignable_ref_41915(this: *mut Self, other: *const Self) {
        (*this).zone_ = (*other).zone_;
        (*this).data_ = std::ptr::null_mut::<CopyAssignable>();
        (*this).end_ = std::ptr::null_mut::<CopyAssignable>();
        (*this).capacity_ = std::ptr::null_mut::<CopyAssignable>();
        Self::internal_op_assign_ZoneVector_CopyAssignable_ref_29260(this, other);
    }

    #[inline]
    pub unsafe fn internal_ctor_ZoneVector_CopyAssignable_ref_c078c(this: *mut Self, other: *mut Self) {
        (*this).zone_ = std::ptr::null_mut::<Zone>();
        (*this).data_ = std::ptr::null_mut::<CopyAssignable>();
        (*this).end_ = std::ptr::null_mut::<CopyAssignable>();
        (*this).capacity_ = std::ptr::null_mut::<CopyAssignable>();
        Self::internal_op_assign_ZoneVector_CopyAssignable_ref_3df7b(this, other);
    }

    #[inline]
    pub unsafe fn internal_dtor_43d6a(this: *mut Self) {
        let mut p = (*this).data_;
        while p < (*this).end_ {
            CopyAssignable::dtor(p);
            p = p.add(1);
        }
        if !(*this).data_.is_null() {}
    }

    /// Assignment operators.
    #[inline]
    pub unsafe fn internal_op_assign_ZoneVector_CopyAssignable_ref_29260(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        let mut src = (*other).data_;
        if Self::capacity(this) >= Self::size(other) && (*this).zone_ == (*other).zone_ {
            let mut dst = (*this).data_;
            while dst < (*this).end_ && src < (*other).end_ {
                *dst = *src;
                src = src.add(1);
                dst = dst.add(1);
            }
            while src < (*other).end_ {
                Self::emplace_at_CopyAssignable_ptr(this, dst, src);
                dst = dst.add(1);
                src = src.add(1);
            }
            let old_end = (*this).end_;
            (*this).end_ = dst;
            let mut p = (*this).end_;
            while p < old_end {
                CopyAssignable::dtor(p);
                p = p.add(1);
            }
        } else {
            let mut p = (*this).data_;
            while p < (*this).end_ {
                CopyAssignable::dtor(p);
                p = p.add(1);
            }
            if !(*this).data_.is_null() {}
            let new_cap = Self::capacity(other);
            if new_cap > 0 {
                (*this).data_ = Zone::internal_AllocateArray_usize_115_76b27::<CopyAssignable>((*this).zone_, new_cap);
                Self::CopyToNewStorage_CopyAssignable_ptr_CopyAssignable_ptr_CopyAssig(
                    this,
                    (*this).data_,
                    (*other).data_,
                    (*other).end_,
                );
            } else {
                (*this).data_ = std::ptr::null_mut::<CopyAssignable>();
            }
            (*this).capacity_ = (*this).data_.add(new_cap);
            (*this).end_ = (*this).data_.add(Self::size(other));
        }
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_ZoneVector_CopyAssignable_ref_3df7b(
        this: *mut Self,
        other: *mut Self,
    ) -> *mut Self {
        // Self-assignment would cause undefined behavior, and is probably a bug.
        // Move-assigning vectors from different zones would have surprising
        // lifetime semantics regardless of how we choose to implement it (keep
        // the old zone? Take the new zone?).
        if (*this).zone_.is_null() {
            (*this).zone_ = (*other).zone_;
        }
        let mut p = (*this).data_;
        while p < (*this).end_ {
            CopyAssignable::dtor(p);
            p = p.add(1);
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = (*other).data_;
        (*this).end_ = (*other).end_;
        (*this).capacity_ = (*other).capacity_;
        // {other.zone_} may stay.
        (*other).capacity_ = std::ptr::null_mut::<CopyAssignable>();
        (*other).end_ = std::ptr::null_mut::<CopyAssignable>();
        (*other).data_ = (*other).end_;
        this
    }

    #[inline]
    pub unsafe fn assign_CopyAssignable_ref(this: *mut Self, new_size: usize, value: *const CopyAssignable) {
        if Self::capacity(this) >= new_size {
            let new_end = (*this).data_.add(new_size);
            let assignable = (*this).data_.add(Self::size(this).min(new_size));
            let mut p = (*this).data_;
            while p < assignable {
                Self::internal_CopyingOverwrite_T_T_aec55(this, p, value);
                p = p.add(1);
            }
            let mut p = assignable;
            while p < new_end {
                Self::CopyToNewStorage_CopyAssignable_ptr_CopyAssignable_ptr(this, p, value);
                p = p.add(1);
            }
            let mut p = new_end;
            while p < (*this).end_ {
                CopyAssignable::dtor(p);
                p = p.add(1);
            }
            (*this).end_ = new_end;
        } else {
            Self::internal_clear_9a152(this);
            Self::internal_EnsureCapacity_usize_af649(this, new_size);
            let new_end = (*this).data_.add(new_size);
            let mut p = (*this).data_;
            while p < new_end {
                Self::emplace_at_CopyAssignable_ptr(this, p, value);
                p = p.add(1);
            }
            (*this).end_ = new_end;
        }
    }

    #[inline]
    pub unsafe fn internal_clear_9a152(this: *mut Self) {
        let mut p = (*this).data_;
        while p < (*this).end_ {
            CopyAssignable::dtor(p);
            p = p.add(1);
        }
        (*this).end_ = (*this).data_;
    }

    #[inline]
    pub unsafe fn internal_reserve_usize_ec248(this: *mut Self, new_cap: usize) {
        Self::internal_EnsureCapacity_usize_af649(this, new_cap);
    }

    #[inline]
    pub unsafe fn insert_3cd3(
        this: *mut Self,
        pos: *const CopyAssignable,
        first: *mut CopyAssignable,
        last: *mut CopyAssignable,
    ) -> *mut CopyAssignable {
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position = Self::PrepareForInsertion_CopyAssignable_ptr(this, pos, count, &raw mut assignable);
        Self::CopyingOverwrite_CopyAssignable_ptr(this, position, first, first.add(assignable));
        Self::CopyToNewStorage_CopyAssignable_ptr_CopyAssignable_ptr_CopyAssig(
            this,
            position.add(assignable),
            first.add(assignable),
            last,
        );
        position
    }

    #[inline]
    pub unsafe fn insert_CopyAssignable_ptr(
        this: *mut Self,
        pos: *const CopyAssignable,
        count: usize,
        value: *const CopyAssignable,
    ) -> *mut CopyAssignable {
        let mut assignable: usize = 0;
        let position = Self::PrepareForInsertion_CopyAssignable_ptr(this, pos, count, &raw mut assignable);
        let mut dst = position;
        let mut stop = dst.add(assignable);
        while dst < stop {
            Self::internal_CopyingOverwrite_T_T_aec55(this, dst, value);
            dst = dst.add(1);
        }
        stop = position.add(count);
        while dst < stop {
            Self::emplace_at_CopyAssignable_ptr(this, dst, value);
            dst = dst.add(1);
        }
        position
    }

    #[inline]
    pub unsafe fn erase_CopyAssignable_ptr(this: *mut Self, pos: *const CopyAssignable) -> *mut CopyAssignable {
        if pos == Self::end(this) as *const CopyAssignable {
            return pos as *mut CopyAssignable;
        }
        Self::erase_CopyAssignable_ptr_usize(this, pos, 1)
    }

    #[inline]
    pub unsafe fn erase_CopyAssignable_ptr_CopyAssignable_ptr(
        this: *mut Self,
        first: *const CopyAssignable,
        last: *const CopyAssignable,
    ) -> *mut CopyAssignable {
        if first == last {
            return first as *mut CopyAssignable;
        }
        Self::erase_CopyAssignable_ptr_usize(this, first, rt::ptr_diff(last, first) as usize)
    }

    #[inline(always)]
    pub unsafe fn internal_EnsureCapacity_usize_af649(this: *mut Self, minimum: usize) {
        if minimum <= Self::capacity(this) {
            return;
        }
        Self::internal_Grow_usize_99f49(this, minimum);
    }

    #[inline(always)]
    pub unsafe fn CopyToNewStorage_CopyAssignable_ptr_CopyAssignable_ptr(
        this: *mut Self,
        dst: *mut CopyAssignable,
        src: *const CopyAssignable,
    ) {
        Self::emplace_at_CopyAssignable_ptr(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn MoveToNewStorage_CopyAssignable_ptr_CopyAssignable_ptr(
        this: *mut Self,
        dst: *mut CopyAssignable,
        src: *mut CopyAssignable,
    ) {
        Self::CopyToNewStorage_CopyAssignable_ptr_CopyAssignable_ptr(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn MovingOverwrite_CopyAssignable_ptr_CopyAssignable_ptr(
        this: *mut Self,
        dst: *mut CopyAssignable,
        src: *mut CopyAssignable,
    ) {
        Self::internal_CopyingOverwrite_T_T_aec55(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn CopyToNewStorage_CopyAssignable_ptr_CopyAssignable_ptr_CopyAssig(
        this: *mut Self,
        mut dst: *mut CopyAssignable,
        mut src: *const CopyAssignable,
        src_end: *const CopyAssignable,
    ) {
        while src < src_end {
            Self::CopyToNewStorage_CopyAssignable_ptr_CopyAssignable_ptr(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn MoveToNewStorage_CopyAssignable_ptr_CopyAssignable_ptr_CopyAssig(
        this: *mut Self,
        mut dst: *mut CopyAssignable,
        mut src: *mut CopyAssignable,
        src_end: *const CopyAssignable,
    ) {
        while (src as *const CopyAssignable) < src_end {
            Self::MoveToNewStorage_CopyAssignable_ptr_CopyAssignable_ptr(this, dst, src);
            CopyAssignable::dtor(src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn CopyingOverwrite_CopyAssignable_ptr(
        this: *mut Self,
        mut dst: *mut CopyAssignable,
        mut src: *const CopyAssignable,
        src_end: *const CopyAssignable,
    ) {
        while src < src_end {
            Self::internal_CopyingOverwrite_T_T_aec55(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn MovingOverwrite_CopyAssignable_ptr_CopyAssignable_ptr_CopyAssig(
        this: *mut Self,
        mut dst: *mut CopyAssignable,
        mut src: *mut CopyAssignable,
        src_end: *const CopyAssignable,
    ) {
        while (src as *const CopyAssignable) < src_end {
            Self::MovingOverwrite_CopyAssignable_ptr_CopyAssignable_ptr(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(never)]
    pub unsafe fn internal_Grow_usize_99f49(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::internal_AllocateArray_usize_115_76b27::<CopyAssignable>((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage_CopyAssignable_ptr_CopyAssignable_ptr_CopyAssig(
                this,
                (*this).data_,
                old_data,
                old_end,
            );
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }

    #[inline]
    pub unsafe fn PrepareForInsertion_CopyAssignable_ptr(
        this: *mut Self,
        pos: *const CopyAssignable,
        count: usize,
        assignable: *mut usize,
    ) -> *mut CopyAssignable {
        rt::check!(
            usize::MAX.wrapping_sub(Self::size(this)) >= count,
            V8_Fatal,
            c"std::numeric_limits<size_t>::max() - size() >= count"
        );
        let index = rt::ptr_diff(pos, (*this).data_) as usize;
        let to_shift = rt::ptr_diff(Self::end(this), pos) as usize;
        if Self::capacity(this) < Self::size(this).wrapping_add(count) {
            *assignable = 0; // Fresh memory is not assignable (must be constructed).
            let old_data = (*this).data_;
            let old_end = (*this).end_;
            let old_size = Self::size(this);
            let new_capacity = Self::NewCapacity(this, old_size.wrapping_add(count));
            (*this).data_ = Zone::internal_AllocateArray_usize_115_76b27::<CopyAssignable>((*this).zone_, new_capacity);
            (*this).end_ = (*this).data_.add(old_size).add(count);
            if !old_data.is_null() {
                Self::MoveToNewStorage_CopyAssignable_ptr_CopyAssignable_ptr_CopyAssig(
                    this,
                    (*this).data_,
                    old_data,
                    pos,
                );
                Self::MoveToNewStorage_CopyAssignable_ptr_CopyAssignable_ptr_CopyAssig(
                    this,
                    (*this).data_.add(index).add(count),
                    pos as *mut CopyAssignable,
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
            let assignable_slots = to_shift.min(count);
            *assignable = assignable_slots;
            // Construct elements in previously-unused area ("HIJ" in the example
            // above). This frees up assignable slots.
            let mut dst = (*this).end_.add(count);
            let mut src = (*this).end_;
            let stop = dst.offset((assignable_slots as isize).wrapping_neg());
            while dst > stop {
                dst = dst.sub(1);
                src = src.sub(1);
                Self::MoveToNewStorage_CopyAssignable_ptr_CopyAssignable_ptr(this, dst, src);
            }
            // Move (by assignment) elements into previously used area. This is
            // "DEFG" in "case 2" in the example above.
            while src as *const CopyAssignable > pos {
                dst = dst.sub(1);
                src = src.sub(1);
                Self::MovingOverwrite_CopyAssignable_ptr_CopyAssignable_ptr(this, dst, src);
            }
            // Not destructing {src} here because that'll happen either in a
            // future iteration (when that spot becomes {dst}) or in {insert()}.
            (*this).end_ = (*this).end_.add(count);
        }
        (*this).data_.add(index)
    }

    #[inline]
    pub unsafe fn erase_CopyAssignable_ptr_usize(
        this: *mut Self,
        first: *const CopyAssignable,
        count: usize,
    ) -> *mut CopyAssignable {
        let position = first as *mut CopyAssignable;
        Self::MovingOverwrite_CopyAssignable_ptr_CopyAssignable_ptr_CopyAssig(
            this,
            position,
            position.add(count),
            Self::end(this),
        );
        let old_end = Self::end(this);
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
        let mut p = (*this).end_;
        while p < old_end {
            CopyAssignable::dtor(p);
            p = p.add(1);
        }
        position
    }

    #[inline]
    pub unsafe fn emplace_at_CopyAssignable_ptr(
        this: *mut Self,
        target: *mut CopyAssignable,
        other: *const CopyAssignable,
    ) {
        CopyAssignable::ctor_CopyAssignable_ref(target, other);
    }
}

impl ZoneVector<MoveAssignable> {
    #[inline]
    pub unsafe fn new_usize_MoveAssignable_Zone_ptr(size: usize, def: *mut MoveAssignable, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::internal_AllocateArray_usize_115_76b27::<MoveAssignable>(zone, size)
            } else {
                std::ptr::null_mut::<MoveAssignable>()
            },
            end_: std::ptr::null_mut::<MoveAssignable>(),
            capacity_: std::ptr::null_mut::<MoveAssignable>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_MoveAssignable_ptr_MoveAssignable_ref_594_10d88(&raw mut this, p, def);
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn new_initializer_list_MoveAssignable(list: initializer_list<MoveAssignable>, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: std::ptr::null_mut::<MoveAssignable>(),
            end_: std::ptr::null_mut::<MoveAssignable>(),
            capacity_: std::ptr::null_mut::<MoveAssignable>(),
        };
        let size = list.size();
        if size > 0 {
            this.data_ = Zone::internal_AllocateArray_usize_115_76b27::<MoveAssignable>(zone, size);
            Self::CopyToNewStorage_MoveAssignable_ptr_MoveAssignable_ptr_MoveAssig(
                &raw mut this,
                this.data_,
                list.begin(),
                list.end(),
            );
        } else {
            this.data_ = std::ptr::null_mut::<MoveAssignable>();
        }
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        this
    }

    #[inline]
    pub unsafe fn internal_ctor_ZoneVector_MoveAssignable_ref_64e6d(this: *mut Self, other: *const Self) {
        (*this).zone_ = (*other).zone_;
        (*this).data_ = std::ptr::null_mut::<MoveAssignable>();
        (*this).end_ = std::ptr::null_mut::<MoveAssignable>();
        (*this).capacity_ = std::ptr::null_mut::<MoveAssignable>();
        Self::internal_op_assign_ZoneVector_MoveAssignable_ref_d0bc3(this, other);
    }

    #[inline]
    pub unsafe fn internal_ctor_ZoneVector_MoveAssignable_ref_74a36(this: *mut Self, other: *mut Self) {
        (*this).zone_ = std::ptr::null_mut::<Zone>();
        (*this).data_ = std::ptr::null_mut::<MoveAssignable>();
        (*this).end_ = std::ptr::null_mut::<MoveAssignable>();
        (*this).capacity_ = std::ptr::null_mut::<MoveAssignable>();
        Self::internal_op_assign_ZoneVector_MoveAssignable_ref_885d2(this, other);
    }

    #[inline]
    pub unsafe fn internal_dtor_250b5(this: *mut Self) {
        let mut p = (*this).data_;
        while p < (*this).end_ {
            MoveAssignable::dtor(p);
            p = p.add(1);
        }
        if !(*this).data_.is_null() {}
    }

    #[inline]
    pub unsafe fn internal_op_assign_ZoneVector_MoveAssignable_ref_d0bc3(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        let mut src = (*other).data_;
        if Self::capacity(this) >= Self::size(other) && (*this).zone_ == (*other).zone_ {
            let mut dst = (*this).data_;
            let mut p = (*this).data_;
            while p < (*this).end_ {
                MoveAssignable::dtor(p);
                p = p.add(1);
            }
            while src < (*other).end_ {
                Self::internal_emplace_at_MoveAssignable_ptr_MoveAssignable_ref_594_10d88(this, dst, src);
                dst = dst.add(1);
                src = src.add(1);
            }
            (*this).end_ = dst;
        } else {
            let mut p = (*this).data_;
            while p < (*this).end_ {
                MoveAssignable::dtor(p);
                p = p.add(1);
            }
            if !(*this).data_.is_null() {}
            let new_cap = Self::capacity(other);
            if new_cap > 0 {
                (*this).data_ = Zone::internal_AllocateArray_usize_115_76b27::<MoveAssignable>((*this).zone_, new_cap);
                Self::CopyToNewStorage_MoveAssignable_ptr_MoveAssignable_ptr_MoveAssig(
                    this,
                    (*this).data_,
                    (*other).data_,
                    (*other).end_,
                );
            } else {
                (*this).data_ = std::ptr::null_mut::<MoveAssignable>();
            }
            (*this).capacity_ = (*this).data_.add(new_cap);
            (*this).end_ = (*this).data_.add(Self::size(other));
        }
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_ZoneVector_MoveAssignable_ref_885d2(
        this: *mut Self,
        other: *mut Self,
    ) -> *mut Self {
        // Self-assignment would cause undefined behavior, and is probably a bug.
        // Move-assigning vectors from different zones would have surprising
        // lifetime semantics regardless of how we choose to implement it (keep
        // the old zone? Take the new zone?).
        if (*this).zone_.is_null() {
            (*this).zone_ = (*other).zone_;
        }
        let mut p = (*this).data_;
        while p < (*this).end_ {
            MoveAssignable::dtor(p);
            p = p.add(1);
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = (*other).data_;
        (*this).end_ = (*other).end_;
        (*this).capacity_ = (*other).capacity_;
        // {other.zone_} may stay.
        (*other).capacity_ = std::ptr::null_mut::<MoveAssignable>();
        (*other).end_ = std::ptr::null_mut::<MoveAssignable>();
        (*other).data_ = (*other).end_;
        this
    }

    #[inline]
    pub unsafe fn assign_MoveAssignable_ref(this: *mut Self, new_size: usize, value: *const MoveAssignable) {
        if Self::capacity(this) >= new_size {
            let new_end = (*this).data_.add(new_size);
            let assignable = (*this).data_.add(Self::size(this).min(new_size));
            let mut p = (*this).data_;
            while p < assignable {
                Self::CopyingOverwrite_MoveAssignable_ptr_MoveAssignable_ptr(this, p, value);
                p = p.add(1);
            }
            let mut p = assignable;
            while p < new_end {
                Self::CopyToNewStorage_MoveAssignable_ptr_MoveAssignable_ptr(this, p, value);
                p = p.add(1);
            }
            let mut p = new_end;
            while p < (*this).end_ {
                MoveAssignable::dtor(p);
                p = p.add(1);
            }
            (*this).end_ = new_end;
        } else {
            Self::internal_clear_6768e(this);
            Self::internal_EnsureCapacity_usize_1f76b(this, new_size);
            let new_end = (*this).data_.add(new_size);
            let mut p = (*this).data_;
            while p < new_end {
                Self::internal_emplace_at_MoveAssignable_ptr_MoveAssignable_ref_594_10d88(this, p, value);
                p = p.add(1);
            }
            (*this).end_ = new_end;
        }
    }

    #[inline]
    pub unsafe fn internal_clear_6768e(this: *mut Self) {
        let mut p = (*this).data_;
        while p < (*this).end_ {
            MoveAssignable::dtor(p);
            p = p.add(1);
        }
        (*this).end_ = (*this).data_;
    }

    #[inline]
    pub unsafe fn internal_reserve_usize_2566e(this: *mut Self, new_cap: usize) {
        Self::internal_EnsureCapacity_usize_1f76b(this, new_cap);
    }

    #[inline]
    pub unsafe fn insert_5de8(
        this: *mut Self,
        pos: *const MoveAssignable,
        first: *mut MoveAssignable,
        last: *mut MoveAssignable,
    ) -> *mut MoveAssignable {
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position = Self::PrepareForInsertion_MoveAssignable_ptr(this, pos, count, &raw mut assignable);
        Self::CopyingOverwrite_MoveAssignable_ptr_MoveAssignable_ptr_MoveAssig(
            this,
            position,
            first,
            first.add(assignable),
        );
        Self::CopyToNewStorage_MoveAssignable_ptr_MoveAssignable_ptr_MoveAssig(
            this,
            position.add(assignable),
            first.add(assignable),
            last,
        );
        position
    }

    #[inline]
    pub unsafe fn insert_MoveAssignable_ptr(
        this: *mut Self,
        pos: *const MoveAssignable,
        count: usize,
        value: *const MoveAssignable,
    ) -> *mut MoveAssignable {
        let mut assignable: usize = 0;
        let position = Self::PrepareForInsertion_MoveAssignable_ptr(this, pos, count, &raw mut assignable);
        let mut dst = position;
        let mut stop = dst.add(assignable);
        while dst < stop {
            Self::CopyingOverwrite_MoveAssignable_ptr_MoveAssignable_ptr(this, dst, value);
            dst = dst.add(1);
        }
        stop = position.add(count);
        while dst < stop {
            Self::internal_emplace_at_MoveAssignable_ptr_MoveAssignable_ref_594_10d88(this, dst, value);
            dst = dst.add(1);
        }
        position
    }

    #[inline]
    pub unsafe fn erase_MoveAssignable_ptr(this: *mut Self, pos: *const MoveAssignable) -> *mut MoveAssignable {
        if pos == Self::end(this) as *const MoveAssignable {
            return pos as *mut MoveAssignable;
        }
        Self::erase_MoveAssignable_ptr_usize(this, pos, 1)
    }

    #[inline]
    pub unsafe fn erase_MoveAssignable_ptr_MoveAssignable_ptr(
        this: *mut Self,
        first: *const MoveAssignable,
        last: *const MoveAssignable,
    ) -> *mut MoveAssignable {
        if first == last {
            return first as *mut MoveAssignable;
        }
        Self::erase_MoveAssignable_ptr_usize(this, first, rt::ptr_diff(last, first) as usize)
    }

    #[inline(always)]
    pub unsafe fn internal_EnsureCapacity_usize_1f76b(this: *mut Self, minimum: usize) {
        if minimum <= Self::capacity(this) {
            return;
        }
        Self::internal_Grow_usize_6fc74(this, minimum);
    }

    #[inline(always)]
    pub unsafe fn CopyToNewStorage_MoveAssignable_ptr_MoveAssignable_ptr(
        this: *mut Self,
        dst: *mut MoveAssignable,
        src: *const MoveAssignable,
    ) {
        Self::internal_emplace_at_MoveAssignable_ptr_MoveAssignable_ref_594_10d88(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn MoveToNewStorage_MoveAssignable_ptr_MoveAssignable_ptr(
        this: *mut Self,
        dst: *mut MoveAssignable,
        src: *mut MoveAssignable,
    ) {
        Self::internal_emplace_at_MoveAssignable_ptr_MoveAssignable_ref_594_376a3(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn CopyingOverwrite_MoveAssignable_ptr_MoveAssignable_ptr(
        this: *mut Self,
        dst: *mut MoveAssignable,
        src: *const MoveAssignable,
    ) {
        MoveAssignable::dtor(dst);
        Self::CopyToNewStorage_MoveAssignable_ptr_MoveAssignable_ptr(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn MovingOverwrite_MoveAssignable_ptr_MoveAssignable_ptr(
        this: *mut Self,
        dst: *mut MoveAssignable,
        src: *mut MoveAssignable,
    ) {
        MoveAssignable::op_assign(dst, src);
    }

    #[inline(always)]
    pub unsafe fn CopyToNewStorage_MoveAssignable_ptr_MoveAssignable_ptr_MoveAssig(
        this: *mut Self,
        mut dst: *mut MoveAssignable,
        mut src: *const MoveAssignable,
        src_end: *const MoveAssignable,
    ) {
        while src < src_end {
            Self::CopyToNewStorage_MoveAssignable_ptr_MoveAssignable_ptr(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn MoveToNewStorage_MoveAssignable_ptr_MoveAssignable_ptr_MoveAssig(
        this: *mut Self,
        mut dst: *mut MoveAssignable,
        mut src: *mut MoveAssignable,
        src_end: *const MoveAssignable,
    ) {
        while (src as *const MoveAssignable) < src_end {
            Self::MoveToNewStorage_MoveAssignable_ptr_MoveAssignable_ptr(this, dst, src);
            MoveAssignable::dtor(src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn CopyingOverwrite_MoveAssignable_ptr_MoveAssignable_ptr_MoveAssig(
        this: *mut Self,
        mut dst: *mut MoveAssignable,
        mut src: *const MoveAssignable,
        src_end: *const MoveAssignable,
    ) {
        while src < src_end {
            Self::CopyingOverwrite_MoveAssignable_ptr_MoveAssignable_ptr(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn MovingOverwrite_MoveAssignable_ptr_MoveAssignable_ptr_MoveAssig(
        this: *mut Self,
        mut dst: *mut MoveAssignable,
        mut src: *mut MoveAssignable,
        src_end: *const MoveAssignable,
    ) {
        while (src as *const MoveAssignable) < src_end {
            Self::MovingOverwrite_MoveAssignable_ptr_MoveAssignable_ptr(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(never)]
    pub unsafe fn internal_Grow_usize_6fc74(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::internal_AllocateArray_usize_115_76b27::<MoveAssignable>((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage_MoveAssignable_ptr_MoveAssignable_ptr_MoveAssig(
                this,
                (*this).data_,
                old_data,
                old_end,
            );
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }

    #[inline]
    pub unsafe fn PrepareForInsertion_MoveAssignable_ptr(
        this: *mut Self,
        pos: *const MoveAssignable,
        count: usize,
        assignable: *mut usize,
    ) -> *mut MoveAssignable {
        rt::check!(
            usize::MAX.wrapping_sub(Self::size(this)) >= count,
            V8_Fatal,
            c"std::numeric_limits<size_t>::max() - size() >= count"
        );
        let index = rt::ptr_diff(pos, (*this).data_) as usize;
        let to_shift = rt::ptr_diff(Self::end(this), pos) as usize;
        if Self::capacity(this) < Self::size(this).wrapping_add(count) {
            *assignable = 0; // Fresh memory is not assignable (must be constructed).
            let old_data = (*this).data_;
            let old_end = (*this).end_;
            let old_size = Self::size(this);
            let new_capacity = Self::NewCapacity(this, old_size.wrapping_add(count));
            (*this).data_ = Zone::internal_AllocateArray_usize_115_76b27::<MoveAssignable>((*this).zone_, new_capacity);
            (*this).end_ = (*this).data_.add(old_size).add(count);
            if !old_data.is_null() {
                Self::MoveToNewStorage_MoveAssignable_ptr_MoveAssignable_ptr_MoveAssig(
                    this,
                    (*this).data_,
                    old_data,
                    pos,
                );
                Self::MoveToNewStorage_MoveAssignable_ptr_MoveAssignable_ptr_MoveAssig(
                    this,
                    (*this).data_.add(index).add(count),
                    pos as *mut MoveAssignable,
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
            let assignable_slots = to_shift.min(count);
            *assignable = assignable_slots;
            // Construct elements in previously-unused area ("HIJ" in the example
            // above). This frees up assignable slots.
            let mut dst = (*this).end_.add(count);
            let mut src = (*this).end_;
            let stop = dst.offset((assignable_slots as isize).wrapping_neg());
            while dst > stop {
                dst = dst.sub(1);
                src = src.sub(1);
                Self::MoveToNewStorage_MoveAssignable_ptr_MoveAssignable_ptr(this, dst, src);
            }
            // Move (by assignment) elements into previously used area. This is
            // "DEFG" in "case 2" in the example above.
            while src as *const MoveAssignable > pos {
                dst = dst.sub(1);
                src = src.sub(1);
                Self::MovingOverwrite_MoveAssignable_ptr_MoveAssignable_ptr(this, dst, src);
            }
            // Not destructing {src} here because that'll happen either in a
            // future iteration (when that spot becomes {dst}) or in {insert()}.
            (*this).end_ = (*this).end_.add(count);
        }
        (*this).data_.add(index)
    }

    #[inline]
    pub unsafe fn erase_MoveAssignable_ptr_usize(
        this: *mut Self,
        first: *const MoveAssignable,
        count: usize,
    ) -> *mut MoveAssignable {
        let position = first as *mut MoveAssignable;
        Self::MovingOverwrite_MoveAssignable_ptr_MoveAssignable_ptr_MoveAssig(
            this,
            position,
            position.add(count),
            Self::end(this),
        );
        let old_end = Self::end(this);
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
        let mut p = (*this).end_;
        while p < old_end {
            MoveAssignable::dtor(p);
            p = p.add(1);
        }
        position
    }

    #[inline]
    pub unsafe fn internal_emplace_at_MoveAssignable_ptr_MoveAssignable_ref_594_10d88(
        this: *mut Self,
        target: *mut MoveAssignable,
        other: *const MoveAssignable,
    ) {
        MoveAssignable::internal_ctor_MoveAssignable_ref_daaf0(target, other);
    }

    #[inline]
    pub unsafe fn internal_emplace_at_MoveAssignable_ptr_MoveAssignable_ref_594_376a3(
        this: *mut Self,
        target: *mut MoveAssignable,
        other: *mut MoveAssignable,
    ) {
        MoveAssignable::internal_ctor_MoveAssignable_ref_01c58(target, other);
    }
}

impl ZoneVector<NotAssignable> {
    #[inline]
    pub unsafe fn new_usize_NotAssignable_Zone_ptr(size: usize, def: *mut NotAssignable, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::internal_AllocateArray_usize_115_76b27::<NotAssignable>(zone, size)
            } else {
                std::ptr::null_mut::<NotAssignable>()
            },
            end_: std::ptr::null_mut::<NotAssignable>(),
            capacity_: std::ptr::null_mut::<NotAssignable>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::emplace_at_NotAssignable_ptr(&raw mut this, p, def);
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn new_initializer_list_NotAssignable(list: initializer_list<NotAssignable>, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: std::ptr::null_mut::<NotAssignable>(),
            end_: std::ptr::null_mut::<NotAssignable>(),
            capacity_: std::ptr::null_mut::<NotAssignable>(),
        };
        let size = list.size();
        if size > 0 {
            this.data_ = Zone::internal_AllocateArray_usize_115_76b27::<NotAssignable>(zone, size);
            Self::CopyToNewStorage_NotAssignable_ptr_NotAssignable_ptr_NotAssignab(
                &raw mut this,
                this.data_,
                list.begin(),
                list.end(),
            );
        } else {
            this.data_ = std::ptr::null_mut::<NotAssignable>();
        }
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        this
    }

    #[inline]
    pub unsafe fn internal_ctor_ZoneVector_NotAssignable_ref_3cd75(this: *mut Self, other: *const Self) {
        (*this).zone_ = (*other).zone_;
        (*this).data_ = std::ptr::null_mut::<NotAssignable>();
        (*this).end_ = std::ptr::null_mut::<NotAssignable>();
        (*this).capacity_ = std::ptr::null_mut::<NotAssignable>();
        Self::internal_op_assign_ZoneVector_NotAssignable_ref_4edc8(this, other);
    }

    #[inline]
    pub unsafe fn internal_ctor_ZoneVector_NotAssignable_ref_0335b(this: *mut Self, other: *mut Self) {
        (*this).zone_ = std::ptr::null_mut::<Zone>();
        (*this).data_ = std::ptr::null_mut::<NotAssignable>();
        (*this).end_ = std::ptr::null_mut::<NotAssignable>();
        (*this).capacity_ = std::ptr::null_mut::<NotAssignable>();
        Self::internal_op_assign_ZoneVector_NotAssignable_ref_ee501(this, other);
    }

    #[inline]
    pub unsafe fn internal_dtor_73458(this: *mut Self) {
        let mut p = (*this).data_;
        while p < (*this).end_ {
            NotAssignable::dtor(p);
            p = p.add(1);
        }
        if !(*this).data_.is_null() {}
    }

    #[inline]
    pub unsafe fn internal_op_assign_ZoneVector_NotAssignable_ref_4edc8(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        let mut src = (*other).data_;
        if Self::capacity(this) >= Self::size(other) && (*this).zone_ == (*other).zone_ {
            let mut dst = (*this).data_;
            let mut p = (*this).data_;
            while p < (*this).end_ {
                NotAssignable::dtor(p);
                p = p.add(1);
            }
            while src < (*other).end_ {
                Self::emplace_at_NotAssignable_ptr(this, dst, src);
                dst = dst.add(1);
                src = src.add(1);
            }
            (*this).end_ = dst;
        } else {
            let mut p = (*this).data_;
            while p < (*this).end_ {
                NotAssignable::dtor(p);
                p = p.add(1);
            }
            if !(*this).data_.is_null() {}
            let new_cap = Self::capacity(other);
            if new_cap > 0 {
                (*this).data_ = Zone::internal_AllocateArray_usize_115_76b27::<NotAssignable>((*this).zone_, new_cap);
                Self::CopyToNewStorage_NotAssignable_ptr_NotAssignable_ptr_NotAssignab(
                    this,
                    (*this).data_,
                    (*other).data_,
                    (*other).end_,
                );
            } else {
                (*this).data_ = std::ptr::null_mut::<NotAssignable>();
            }
            (*this).capacity_ = (*this).data_.add(new_cap);
            (*this).end_ = (*this).data_.add(Self::size(other));
        }
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_ZoneVector_NotAssignable_ref_ee501(
        this: *mut Self,
        other: *mut Self,
    ) -> *mut Self {
        // Self-assignment would cause undefined behavior, and is probably a bug.
        // Move-assigning vectors from different zones would have surprising
        // lifetime semantics regardless of how we choose to implement it (keep
        // the old zone? Take the new zone?).
        if (*this).zone_.is_null() {
            (*this).zone_ = (*other).zone_;
        }
        let mut p = (*this).data_;
        while p < (*this).end_ {
            NotAssignable::dtor(p);
            p = p.add(1);
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = (*other).data_;
        (*this).end_ = (*other).end_;
        (*this).capacity_ = (*other).capacity_;
        // {other.zone_} may stay.
        (*other).capacity_ = std::ptr::null_mut::<NotAssignable>();
        (*other).end_ = std::ptr::null_mut::<NotAssignable>();
        (*other).data_ = (*other).end_;
        this
    }

    #[inline]
    pub unsafe fn assign_NotAssignable_ref(this: *mut Self, new_size: usize, value: *const NotAssignable) {
        if Self::capacity(this) >= new_size {
            let new_end = (*this).data_.add(new_size);
            let assignable = (*this).data_.add(Self::size(this).min(new_size));
            let mut p = (*this).data_;
            while p < assignable {
                Self::CopyingOverwrite_NotAssignable_ptr_NotAssignable_ptr(this, p, value);
                p = p.add(1);
            }
            let mut p = assignable;
            while p < new_end {
                Self::CopyToNewStorage_NotAssignable_ptr_NotAssignable_ptr(this, p, value);
                p = p.add(1);
            }
            let mut p = new_end;
            while p < (*this).end_ {
                NotAssignable::dtor(p);
                p = p.add(1);
            }
            (*this).end_ = new_end;
        } else {
            Self::internal_clear_015d6(this);
            Self::internal_EnsureCapacity_usize_2876f(this, new_size);
            let new_end = (*this).data_.add(new_size);
            let mut p = (*this).data_;
            while p < new_end {
                Self::emplace_at_NotAssignable_ptr(this, p, value);
                p = p.add(1);
            }
            (*this).end_ = new_end;
        }
    }

    #[inline]
    pub unsafe fn internal_clear_015d6(this: *mut Self) {
        let mut p = (*this).data_;
        while p < (*this).end_ {
            NotAssignable::dtor(p);
            p = p.add(1);
        }
        (*this).end_ = (*this).data_;
    }

    #[inline]
    pub unsafe fn internal_reserve_usize_5f54c(this: *mut Self, new_cap: usize) {
        Self::internal_EnsureCapacity_usize_2876f(this, new_cap);
    }

    #[inline]
    pub unsafe fn insert_5ac9(
        this: *mut Self,
        pos: *const NotAssignable,
        first: *mut NotAssignable,
        last: *mut NotAssignable,
    ) -> *mut NotAssignable {
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position = Self::PrepareForInsertion_NotAssignable_ptr(this, pos, count, &raw mut assignable);
        Self::CopyingOverwrite_NotAssignable_ptr_NotAssignable_ptr_NotAssignab(
            this,
            position,
            first,
            first.add(assignable),
        );
        Self::CopyToNewStorage_NotAssignable_ptr_NotAssignable_ptr_NotAssignab(
            this,
            position.add(assignable),
            first.add(assignable),
            last,
        );
        position
    }

    #[inline]
    pub unsafe fn insert_NotAssignable_ptr(
        this: *mut Self,
        pos: *const NotAssignable,
        count: usize,
        value: *const NotAssignable,
    ) -> *mut NotAssignable {
        let mut assignable: usize = 0;
        let position = Self::PrepareForInsertion_NotAssignable_ptr(this, pos, count, &raw mut assignable);
        let mut dst = position;
        let mut stop = dst.add(assignable);
        while dst < stop {
            Self::CopyingOverwrite_NotAssignable_ptr_NotAssignable_ptr(this, dst, value);
            dst = dst.add(1);
        }
        stop = position.add(count);
        while dst < stop {
            Self::emplace_at_NotAssignable_ptr(this, dst, value);
            dst = dst.add(1);
        }
        position
    }

    #[inline]
    pub unsafe fn erase_NotAssignable_ptr(this: *mut Self, pos: *const NotAssignable) -> *mut NotAssignable {
        if pos == Self::end(this) as *const NotAssignable {
            return pos as *mut NotAssignable;
        }
        Self::erase_NotAssignable_ptr_usize(this, pos, 1)
    }

    #[inline]
    pub unsafe fn erase_NotAssignable_ptr_NotAssignable_ptr(
        this: *mut Self,
        first: *const NotAssignable,
        last: *const NotAssignable,
    ) -> *mut NotAssignable {
        if first == last {
            return first as *mut NotAssignable;
        }
        Self::erase_NotAssignable_ptr_usize(this, first, rt::ptr_diff(last, first) as usize)
    }

    #[inline(always)]
    pub unsafe fn internal_EnsureCapacity_usize_2876f(this: *mut Self, minimum: usize) {
        if minimum <= Self::capacity(this) {
            return;
        }
        Self::internal_Grow_usize_5a6bf(this, minimum);
    }

    #[inline(always)]
    pub unsafe fn CopyToNewStorage_NotAssignable_ptr_NotAssignable_ptr(
        this: *mut Self,
        dst: *mut NotAssignable,
        src: *const NotAssignable,
    ) {
        Self::emplace_at_NotAssignable_ptr(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn MoveToNewStorage_NotAssignable_ptr_NotAssignable_ptr(
        this: *mut Self,
        dst: *mut NotAssignable,
        src: *mut NotAssignable,
    ) {
        Self::CopyToNewStorage_NotAssignable_ptr_NotAssignable_ptr(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn CopyingOverwrite_NotAssignable_ptr_NotAssignable_ptr(
        this: *mut Self,
        dst: *mut NotAssignable,
        src: *const NotAssignable,
    ) {
        NotAssignable::dtor(dst);
        Self::CopyToNewStorage_NotAssignable_ptr_NotAssignable_ptr(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn MovingOverwrite(this: *mut Self, dst: *mut NotAssignable, src: *mut NotAssignable) {
        Self::CopyingOverwrite_NotAssignable_ptr_NotAssignable_ptr(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn CopyToNewStorage_NotAssignable_ptr_NotAssignable_ptr_NotAssignab(
        this: *mut Self,
        mut dst: *mut NotAssignable,
        mut src: *const NotAssignable,
        src_end: *const NotAssignable,
    ) {
        while src < src_end {
            Self::CopyToNewStorage_NotAssignable_ptr_NotAssignable_ptr(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn MoveToNewStorage_NotAssignable_ptr_NotAssignable_ptr_NotAssignab(
        this: *mut Self,
        mut dst: *mut NotAssignable,
        mut src: *mut NotAssignable,
        src_end: *const NotAssignable,
    ) {
        while (src as *const NotAssignable) < src_end {
            Self::MoveToNewStorage_NotAssignable_ptr_NotAssignable_ptr(this, dst, src);
            NotAssignable::dtor(src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn CopyingOverwrite_NotAssignable_ptr_NotAssignable_ptr_NotAssignab(
        this: *mut Self,
        mut dst: *mut NotAssignable,
        mut src: *const NotAssignable,
        src_end: *const NotAssignable,
    ) {
        while src < src_end {
            Self::CopyingOverwrite_NotAssignable_ptr_NotAssignable_ptr(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn MovingOverwrite_NotAssignable_ptr(
        this: *mut Self,
        mut dst: *mut NotAssignable,
        mut src: *mut NotAssignable,
        src_end: *const NotAssignable,
    ) {
        while (src as *const NotAssignable) < src_end {
            Self::MovingOverwrite(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(never)]
    pub unsafe fn internal_Grow_usize_5a6bf(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::internal_AllocateArray_usize_115_76b27::<NotAssignable>((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage_NotAssignable_ptr_NotAssignable_ptr_NotAssignab(
                this,
                (*this).data_,
                old_data,
                old_end,
            );
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }

    #[inline]
    pub unsafe fn PrepareForInsertion_NotAssignable_ptr(
        this: *mut Self,
        pos: *const NotAssignable,
        count: usize,
        assignable: *mut usize,
    ) -> *mut NotAssignable {
        rt::check!(
            usize::MAX.wrapping_sub(Self::size(this)) >= count,
            V8_Fatal,
            c"std::numeric_limits<size_t>::max() - size() >= count"
        );
        let index = rt::ptr_diff(pos, (*this).data_) as usize;
        let to_shift = rt::ptr_diff(Self::end(this), pos) as usize;
        if Self::capacity(this) < Self::size(this).wrapping_add(count) {
            *assignable = 0; // Fresh memory is not assignable (must be constructed).
            let old_data = (*this).data_;
            let old_end = (*this).end_;
            let old_size = Self::size(this);
            let new_capacity = Self::NewCapacity(this, old_size.wrapping_add(count));
            (*this).data_ = Zone::internal_AllocateArray_usize_115_76b27::<NotAssignable>((*this).zone_, new_capacity);
            (*this).end_ = (*this).data_.add(old_size).add(count);
            if !old_data.is_null() {
                Self::MoveToNewStorage_NotAssignable_ptr_NotAssignable_ptr_NotAssignab(
                    this,
                    (*this).data_,
                    old_data,
                    pos,
                );
                Self::MoveToNewStorage_NotAssignable_ptr_NotAssignable_ptr_NotAssignab(
                    this,
                    (*this).data_.add(index).add(count),
                    pos as *mut NotAssignable,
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
            let assignable_slots = to_shift.min(count);
            *assignable = assignable_slots;
            // Construct elements in previously-unused area ("HIJ" in the example
            // above). This frees up assignable slots.
            let mut dst = (*this).end_.add(count);
            let mut src = (*this).end_;
            let stop = dst.offset((assignable_slots as isize).wrapping_neg());
            while dst > stop {
                dst = dst.sub(1);
                src = src.sub(1);
                Self::MoveToNewStorage_NotAssignable_ptr_NotAssignable_ptr(this, dst, src);
            }
            // Move (by assignment) elements into previously used area. This is
            // "DEFG" in "case 2" in the example above.
            while src as *const NotAssignable > pos {
                dst = dst.sub(1);
                src = src.sub(1);
                Self::MovingOverwrite(this, dst, src);
            }
            // Not destructing {src} here because that'll happen either in a
            // future iteration (when that spot becomes {dst}) or in {insert()}.
            (*this).end_ = (*this).end_.add(count);
        }
        (*this).data_.add(index)
    }

    #[inline]
    pub unsafe fn erase_NotAssignable_ptr_usize(
        this: *mut Self,
        first: *const NotAssignable,
        count: usize,
    ) -> *mut NotAssignable {
        let position = first as *mut NotAssignable;
        Self::MovingOverwrite_NotAssignable_ptr(this, position, position.add(count), Self::end(this));
        let old_end = Self::end(this);
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
        let mut p = (*this).end_;
        while p < old_end {
            NotAssignable::dtor(p);
            p = p.add(1);
        }
        position
    }

    #[inline]
    pub unsafe fn emplace_at_NotAssignable_ptr(
        this: *mut Self,
        target: *mut NotAssignable,
        other: *const NotAssignable,
    ) {
        NotAssignable::ctor_NotAssignable_ref(target, other);
    }
}

impl ZoneVector<usize> {
    #[inline]
    pub unsafe fn internal_resize_usize_448f7(this: *mut Self, new_size: usize) {
        Self::internal_EnsureCapacity_usize_0c955(this, new_size);
        let new_end = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::internal_emplace_at_T_T_594_72c1d(this, p, 0);
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }
}

impl ZoneVector<RpoNumber> {
    #[inline]
    pub unsafe fn internal_resize_usize_eb4f7(this: *mut Self, new_size: usize) {
        Self::internal_EnsureCapacity_usize_0c955(this, new_size);
        let new_end = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::internal_emplace_at_T_T_594_72c1d(this, p, RpoNumber::new());
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }
}

impl ZoneVector<WasmModuleBuilder_RecGroup> {
    #[inline]
    pub unsafe fn emplace_back_i32_ref_u32_ref(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut u32,
    ) -> *mut WasmModuleBuilder_RecGroup {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, {
            let mut v_3 = rt::room!(WasmModuleBuilder_RecGroup);
            v_3.start_index = *args as u32;
            v_3.size = *args_2;
            v_3
        });
        ptr
    }
}

impl ZoneAbslFlatHashMap_ae9c {
    #[inline]
    pub unsafe fn internal_dtor_511c9(this: *mut Self) {
        flat_hash_map_dae9::absl_dtor_d6172(this as *mut flat_hash_map_dae9);
    }
}

/// A wrapper subclass for absl::flat_hash_set to make it easy to construct one
/// that uses a zone allocator. If you want to use a user-defined type as key
/// (K), you'll need to define a AbslHashValue function for it (see
/// https://abseil.io/docs/cpp/guides/hash).
impl rt::Destroy for ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32) {
        ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32::internal_dtor_9c0c0(this)
    }
}

impl ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        flat_hash_set_u32_Hash_u32_bae3::ctor_flat_hash_set_u32_Hash_u32_bae3_ref(
            this as *mut flat_hash_set_u32_Hash_u32_bae3,
            p1 as *const flat_hash_set_u32_Hash_u32_bae3,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_9c0c0(this: *mut Self) {
        flat_hash_set_u32_Hash_u32_bae3::absl_dtor_0a5da(this as *mut flat_hash_set_u32_Hash_u32_bae3);
    }
}
