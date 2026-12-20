// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-compact-set.h

use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::lib::__algorithm::binary_search::binary_search_i32_ptr_ptr_i32_ptr;
use crate::test_::unittests::copies::lib::__algorithm::copy::copy_i32_ptr_ptr_i32_ptr_ptr;
use crate::test_::unittests::copies::lib::__algorithm::lower_bound::{
    lower_bound_i32_ptr_ptr_const_i32_ptr, lower_bound_i32_ptr_ptr_i32_ptr,
};
use crate::test_::unittests::copies::src::base::pointer_with_payload::{PointerWithPayload_void_Tag_2, op_eq_void_Tag_2};
use crate::test_::unittests::copies::src::base::vector::Vector_i32_ptr;
use crate::test_::unittests::zone::zone_compact_set_unittest::{HandleLike, ZoneCompactSetTraits_HandleLike};

// A Zone-allocated set which has a compact encoding of zero and one values.
// Two or more values will be stored as a sorted list, which is copied on write
// to keep the ZoneCompactSet copy constructor trivial. Note that this means
// that insertions past the first value will trigger an allocation and copy of
// the existing elements -- ZoneCompactSet should be preferred for cases where
// we mostly have only zero or one values.
//
// T must be a Handle-like type with a specialization of ZoneCompactSetTraits.
// In particular, it must be a trivial wrapper of a pointer to actual data --
// ZoneCompactSet will store this pointer rather than the T type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSet_HandleLike {
    pub data_: PointerWithPayload_void_Tag_2,
}

impl ZoneCompactSet_HandleLike {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: PointerWithPayload_void_Tag_2::new(Self::kEmptyTag) } }

    #[inline]
    pub unsafe fn is_empty(self) -> bool { op_eq_void_Tag_2(self.data_, Self::EmptyValue()) }

    #[inline]
    pub unsafe fn size(self) -> usize {
        if self.is_empty() {
            return 0;
        }
        if self.is_singleton() {
            return 1;
        }
        (*self.list()).size()
    }

    #[inline]
    pub unsafe fn at(self, i: usize) -> HandleLike {
        if self.is_singleton() {
            return ZoneCompactSetTraits_HandleLike::PointerToHandle(self.singleton());
        }
        ZoneCompactSetTraits_HandleLike::PointerToHandle(*(*self.list()).at(i as i32 as usize))
    }

    #[inline]
    pub unsafe fn insert(this: *mut Self, handle: HandleLike, zone: *mut Zone) {
        let value = ZoneCompactSetTraits_HandleLike::HandleToPointer(handle);
        if (*this).is_empty() {
            (*this).data_ = PointerWithPayload_void_Tag_2::new_void_ptr(value as *mut rt::c_void, Self::kSingletonTag);
        } else if (*this).is_singleton() {
            if (*this).singleton() == value {
                return;
            }
            let list = Self::NewList(this, 2, zone);
            if (*this).singleton() < value {
                *(*list).op_index(0) = (*this).singleton();
                *(*list).op_index(1) = value;
            } else {
                *(*list).op_index(0) = value;
                *(*list).op_index(1) = (*this).singleton();
            }
            (*this).data_ = PointerWithPayload_void_Tag_2::new_void_ptr(list as *mut rt::c_void, Self::kListTag);
        } else {
            let current_list: *const Vector_i32_ptr = (*this).list();
            let it = lower_bound_i32_ptr_ptr_i32_ptr((*current_list).begin(), (*current_list).end(), &raw const value);
            if it != (*current_list).end() && *it == value {
                // Already in the list.
                return;
            }
            // We need to copy the list to mutate it, so that trivial copies of the
            // data_ pointer don't observe changes to the list.
            // TODO(leszeks): Avoid copying on every insertion by introducing some
            // concept of mutable/immutable/frozen/CoW sets.
            let new_list = Self::NewList(this, (*current_list).size().wrapping_add(1), zone);
            let mut new_it: *mut *mut i32 = (*new_list).begin();
            new_it = copy_i32_ptr_ptr_i32_ptr_ptr((*current_list).begin(), it, new_it);
            let v_1 = new_it;
            new_it = v_1.add(1);
            *v_1 = value;
            new_it = copy_i32_ptr_ptr_i32_ptr_ptr(it, (*current_list).end(), new_it);
            (*this).data_ = PointerWithPayload_void_Tag_2::new_void_ptr(new_list as *mut rt::c_void, Self::kListTag);
        }
    }

    #[inline]
    pub unsafe fn contains_ZoneCompactSet_HandleLike_ref(self, other: Self) -> bool {
        if op_eq_void_Tag_2(self.data_, other.data_) {
            return true;
        }
        if self.is_empty() {
            return false;
        }
        if other.is_empty() {
            return true;
        }
        if self.is_singleton() {
            return false;
        }
        let list: *const Vector_i32_ptr = self.list();
        if other.is_singleton() {
            return binary_search_i32_ptr_ptr_i32_ptr((*list).begin(), (*list).end(), &other.singleton());
        }
        // For each element in the `other` list, find the matching element in this
        // list. Since both lists are sorted, each search candidate will be larger
        // than the previous, and each found element will be the lower bound for
        // the search of the next element.
        let mut it: *mut *mut i32 = (*list).begin();
        let range_1: *const Vector_i32_ptr = other.list();
        for at_1 in rt::each((*range_1).begin(), (*range_1).end()) {
            let pointer = *at_1 as *const i32;
            it = lower_bound_i32_ptr_ptr_const_i32_ptr(it, (*list).end(), &raw const pointer);
            if it == (*list).end() || *it as *const i32 != pointer {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn contains(self, handle: HandleLike) -> bool {
        if self.is_empty() {
            return false;
        }
        let pointer = ZoneCompactSetTraits_HandleLike::HandleToPointer(handle);
        if self.is_singleton() {
            return self.singleton() == pointer;
        }
        let list: *const Vector_i32_ptr = self.list();
        binary_search_i32_ptr_ptr_i32_ptr((*list).begin(), (*list).end(), &raw const pointer)
    }

    #[inline]
    pub unsafe fn remove(this: *mut Self, handle: HandleLike, zone: *mut Zone) {
        if (*this).is_empty() {
            return;
        }
        let pointer = ZoneCompactSetTraits_HandleLike::HandleToPointer(handle);
        if (*this).is_singleton() {
            if (*this).singleton() == pointer {
                (*this).data_ = Self::EmptyValue();
            }
            return;
        }
        let current_list: *const Vector_i32_ptr = (*this).list();
        let found_it =
            lower_bound_i32_ptr_ptr_i32_ptr((*current_list).begin(), (*current_list).end(), &raw const pointer);
        if found_it == (*current_list).end() || *found_it != pointer {
            // Not in the list.
            return;
        }
        if (*current_list).size() == 2 {
            let mut other_value = std::ptr::null_mut::<i32>();
            if found_it == (*current_list).begin() {
                other_value = *(*current_list).at(1);
            } else {
                other_value = *(*current_list).at(0);
            }
            (*this).data_ =
                PointerWithPayload_void_Tag_2::new_void_ptr(other_value as *mut rt::c_void, Self::kSingletonTag);
            return;
        }
        // We need to copy the list to mutate it, so that trivial copies of the
        // data_ pointer don't observe changes to the list.
        let new_list = Self::NewList(this, (*current_list).size().wrapping_sub(1), zone);
        let mut new_it: *mut *mut i32 = (*new_list).begin();
        new_it = copy_i32_ptr_ptr_i32_ptr_ptr((*current_list).begin(), found_it, new_it);
        new_it = copy_i32_ptr_ptr_i32_ptr_ptr(found_it.add(1), (*current_list).end(), new_it);
        (*this).data_ = PointerWithPayload_void_Tag_2::new_void_ptr(new_list as *mut rt::c_void, Self::kListTag);
    }
}

pub type ZoneCompactSet_HandleLike_Tag = u32;
impl ZoneCompactSet_HandleLike {
    pub const kSingletonTag: ZoneCompactSet_HandleLike_Tag = 0;
    pub const kEmptyTag: ZoneCompactSet_HandleLike_Tag = 1;
    pub const kListTag: ZoneCompactSet_HandleLike_Tag = 2;

    #[inline]
    pub unsafe fn is_singleton(self) -> bool { self.data_.GetPayload() as i32 == Self::kSingletonTag as i32 }

    #[inline]
    pub unsafe fn list(self) -> *const Vector_i32_ptr {
        self.data_.GetPointerWithKnownPayload(Self::kListTag) as *const Vector_i32_ptr
    }

    #[inline]
    pub unsafe fn singleton(self) -> *mut i32 { self.data_.GetPointerWithKnownPayload(Self::kSingletonTag) as *mut i32 }

    #[inline]
    pub unsafe fn NewList(this: *mut Self, mut size: usize, zone: *mut Zone) -> *mut Vector_i32_ptr {
        // We need to allocate both the List, and the backing store of the list, in
        // the zone, so that we have a List pointer and not an on-stack List (which
        // we can't use in the `data_` pointer).
        Zone::New_Vector_i32_ptr_026d(zone, &mut Zone::AllocateArray_i32_ptr_i32_ptr_array(zone, size), &raw mut size)
    }

    #[inline]
    pub unsafe fn EmptyValue() -> PointerWithPayload_void_Tag_2 {
        PointerWithPayload_void_Tag_2::new_void_ptr(std::ptr::null_mut::<rt::c_void>(), Self::kEmptyTag)
    }
}
