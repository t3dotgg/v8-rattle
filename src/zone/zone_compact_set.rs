// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-compact-set.h

use crate::lib::__algorithm::binary_search::binary_search_6eef;
use crate::lib::__algorithm::sort::sort_ObjectData_ptr_ptr;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::pointer_with_payload::{PointerWithPayload_void_Tag_2, op_eq_void_Tag_2};
use crate::src::base::vector::Vector_ObjectData_ptr;
use crate::src::compiler::heap_refs::{MapRef, ObjectData, ZoneCompactSetTraits_MapRef, op_shl};
use crate::src::copies::lib::__algorithm::copy::copy_4d6d;
use crate::src::copies::lib::__algorithm::equal::equal_63e6;
use crate::src::copies::lib::__algorithm::lower_bound::{lower_bound_5e1c, lower_bound_e5be};
use crate::src::copies::lib::initializer_list::initializer_list_MapRef;
use crate::src::zone::zone::Zone;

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
pub struct ZoneCompactSet_MapRef {
    pub data_: PointerWithPayload_void_Tag_2,
}

impl ZoneCompactSet_MapRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: PointerWithPayload_void_Tag_2::new_Tag(Self::kEmptyTag) } }

    #[inline]
    pub unsafe fn new_MapRef(handle: MapRef) -> Self {
        Self {
            data_: PointerWithPayload_void_Tag_2::new_void_ptr(
                ZoneCompactSetTraits_MapRef::HandleToPointer(handle) as *mut rt::c_void,
                Self::kSingletonTag,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_initializer_list_MapRef(handles: initializer_list_MapRef, zone: *mut Zone) -> Self {
        Self::new_const_MapRef_ptr_a2c6(handles.begin(), handles.end(), zone)
    }

    #[inline]
    pub unsafe fn new_const_MapRef_ptr_a2c6(first: *const MapRef, last: *const MapRef, zone: *mut Zone) -> Self {
        let mut this = Self { data_: PointerWithPayload_void_Tag_2::new() };
        let size: isize = rt::ptr_diff(last, first);
        if size == 0 {
            this.data_ = Self::EmptyValue();
        } else if size == 1 {
            this.data_ = PointerWithPayload_void_Tag_2::new_void_ptr(
                ZoneCompactSetTraits_MapRef::HandleToPointer(*first) as *mut rt::c_void,
                Self::kSingletonTag,
            );
        } else {
            let list = Self::NewList(&raw mut this, size as usize, zone);
            let mut list_it: *mut *mut ObjectData = (*list).begin();
            let mut it = first;
            while it != last {
                *list_it = ZoneCompactSetTraits_MapRef::HandleToPointer(*it);
                list_it = list_it.add(1);
                it = it.add(1);
            }
            sort_ObjectData_ptr_ptr((*list).begin(), (*list).end());
            this.data_ = PointerWithPayload_void_Tag_2::new_void_ptr(list as *mut rt::c_void, Self::kListTag);
        }
        this
    }

    #[inline]
    pub unsafe fn new_const_iterator_314e(
        first: ZoneCompactSet_MapRef_const_iterator,
        last: ZoneCompactSet_MapRef_const_iterator,
        zone: *mut Zone,
    ) -> Self {
        let mut this = Self { data_: PointerWithPayload_void_Tag_2::new() };
        let size: isize = last.op_sub(first);
        if size == 0 {
            this.data_ = Self::EmptyValue();
        } else if size == 1 {
            this.data_ = PointerWithPayload_void_Tag_2::new_void_ptr(
                ZoneCompactSetTraits_MapRef::HandleToPointer(first.op_deref()) as *mut rt::c_void,
                Self::kSingletonTag,
            );
        } else {
            let list = Self::NewList(&raw mut this, size as usize, zone);
            let mut list_it: *mut *mut ObjectData = (*list).begin();
            let mut it = first;
            while it.op_ne(last) {
                *list_it = ZoneCompactSetTraits_MapRef::HandleToPointer(it.op_deref());
                list_it = list_it.add(1);
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut it);
            }
            sort_ObjectData_ptr_ptr((*list).begin(), (*list).end());
            this.data_ = PointerWithPayload_void_Tag_2::new_void_ptr(list as *mut rt::c_void, Self::kListTag);
        }
        this
    }

    #[inline]
    pub unsafe fn Clone_(this: *const Self, zone: *mut Zone) -> Self {
        Self::new_const_iterator_314e(Self::begin(this), Self::end(this), zone)
    }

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
    pub unsafe fn at(self, i: usize) -> MapRef {
        if self.is_singleton() {
            return ZoneCompactSetTraits_MapRef::PointerToHandle(self.singleton());
        }
        ZoneCompactSetTraits_MapRef::PointerToHandle(*(*self.list()).at(i as i32 as usize))
    }

    #[inline]
    pub unsafe fn op_index(self, i: usize) -> MapRef { self.at(i) }

    #[inline]
    pub unsafe fn insert(this: *mut Self, handle: MapRef, zone: *mut Zone) {
        let value = ZoneCompactSetTraits_MapRef::HandleToPointer(handle);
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
            let current_list: *const Vector_ObjectData_ptr = (*this).list();
            let it = lower_bound_e5be((*current_list).begin(), (*current_list).end(), &raw const value);
            if it != (*current_list).end() && *it == value {
                // Already in the list.
                return;
            }
            // We need to copy the list to mutate it, so that trivial copies of the
            // data_ pointer don't observe changes to the list.
            // TODO(leszeks): Avoid copying on every insertion by introducing some
            // concept of mutable/immutable/frozen/CoW sets.
            let new_list = Self::NewList(this, (*current_list).size().wrapping_add(1), zone);
            let mut new_it: *mut *mut ObjectData = (*new_list).begin();
            new_it = copy_4d6d((*current_list).begin(), it, new_it);
            let v_1 = new_it;
            new_it = v_1.add(1);
            *v_1 = value;
            new_it = copy_4d6d(it, (*current_list).end(), new_it);
            (*this).data_ = PointerWithPayload_void_Tag_2::new_void_ptr(new_list as *mut rt::c_void, Self::kListTag);
        }
    }

    #[inline]
    pub unsafe fn Union(this: *mut Self, other: *const Self, zone: *mut Zone) {
        let mut i: usize = 0;
        while i < (*other).size() {
            Self::insert(this, (*other).at(i), zone);
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn contains_ZoneCompactSet_MapRef_ref(self, other: Self) -> bool {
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
        let list: *const Vector_ObjectData_ptr = self.list();
        if other.is_singleton() {
            return binary_search_6eef((*list).begin(), (*list).end(), &other.singleton());
        }
        // For each element in the `other` list, find the matching element in this
        // list. Since both lists are sorted, each search candidate will be larger
        // than the previous, and each found element will be the lower bound for
        // the search of the next element.
        let mut it: *mut *mut ObjectData = (*list).begin();
        let range_1: *const Vector_ObjectData_ptr = other.list();
        for at_1 in rt::each((*range_1).begin(), (*range_1).end()) {
            let pointer = *at_1 as *const ObjectData;
            it = lower_bound_5e1c(it, (*list).end(), &raw const pointer);
            if it == (*list).end() || *it as *const ObjectData != pointer {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, handle: MapRef) -> bool {
        if (*this).is_empty() {
            return false;
        }
        let pointer = ZoneCompactSetTraits_MapRef::HandleToPointer(handle);
        if (*this).is_singleton() {
            return (*this).singleton() == pointer;
        }
        let list: *const Vector_ObjectData_ptr = (*this).list();
        binary_search_6eef((*list).begin(), (*list).end(), &raw const pointer)
    }

    #[inline]
    pub unsafe fn remove(this: *mut Self, handle: MapRef, zone: *mut Zone) {
        if (*this).is_empty() {
            return;
        }
        let pointer = ZoneCompactSetTraits_MapRef::HandleToPointer(handle);
        if (*this).is_singleton() {
            if (*this).singleton() == pointer {
                (*this).data_ = Self::EmptyValue();
            }
            return;
        }
        let current_list: *const Vector_ObjectData_ptr = (*this).list();
        let found_it = lower_bound_e5be((*current_list).begin(), (*current_list).end(), &raw const pointer);
        if found_it == (*current_list).end() || *found_it != pointer {
            // Not in the list.
            return;
        }
        if (*current_list).size() == 2 {
            let mut other_value = std::ptr::null_mut::<ObjectData>();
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
        let mut new_it: *mut *mut ObjectData = (*new_list).begin();
        new_it = copy_4d6d((*current_list).begin(), found_it, new_it);
        new_it = copy_4d6d(found_it.add(1), (*current_list).end(), new_it);
        (*this).data_ = PointerWithPayload_void_Tag_2::new_void_ptr(new_list as *mut rt::c_void, Self::kListTag);
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).data_ = Self::EmptyValue(); }
}

#[inline]
pub unsafe fn op_eq(lhs: ZoneCompactSet_MapRef, rhs: ZoneCompactSet_MapRef) -> bool {
    if op_eq_void_Tag_2(lhs.data_, rhs.data_) {
        return true;
    }
    if lhs.is_list() && rhs.is_list() {
        let lhs_list: *const Vector_ObjectData_ptr = lhs.list();
        let rhs_list: *const Vector_ObjectData_ptr = rhs.list();
        return equal_63e6((*lhs_list).begin(), (*lhs_list).end(), (*rhs_list).begin(), (*rhs_list).end());
    }
    false
}

#[inline]
pub unsafe fn op_ne(lhs: ZoneCompactSet_MapRef, rhs: ZoneCompactSet_MapRef) -> bool { !op_eq(lhs, rhs) }

#[inline]
pub unsafe fn hash_value(set: ZoneCompactSet_MapRef) -> usize { set.data_.raw() }

pub type ZoneCompactSet_MapRef_Tag = u32;
impl ZoneCompactSet_MapRef {
    pub const kSingletonTag: ZoneCompactSet_MapRef_Tag = 0;
    pub const kEmptyTag: ZoneCompactSet_MapRef_Tag = 1;
    pub const kListTag: ZoneCompactSet_MapRef_Tag = 2;

    #[inline]
    pub unsafe fn is_singleton(self) -> bool { self.data_.GetPayload() as i32 == Self::kSingletonTag as i32 }

    #[inline]
    pub unsafe fn is_list(self) -> bool { self.data_.GetPayload() as i32 == Self::kListTag as i32 }

    #[inline]
    pub unsafe fn list(self) -> *const Vector_ObjectData_ptr {
        self.data_.GetPointerWithKnownPayload(Self::kListTag) as *const Vector_ObjectData_ptr
    }

    #[inline]
    pub unsafe fn singleton(self) -> *mut ObjectData {
        self.data_.GetPointerWithKnownPayload(Self::kSingletonTag) as *mut ObjectData
    }

    #[inline]
    pub unsafe fn NewList(this: *mut Self, mut size: usize, zone: *mut Zone) -> *mut Vector_ObjectData_ptr {
        // We need to allocate both the List, and the backing store of the list, in
        // the zone, so that we have a List pointer and not an on-stack List (which
        // we can't use in the `data_` pointer).
        Zone::New_e5a4(zone, &mut Zone::AllocateArray_ObjectData_ptr_0d73(zone, size), &raw mut size)
    }

    #[inline]
    pub unsafe fn EmptyValue() -> PointerWithPayload_void_Tag_2 {
        PointerWithPayload_void_Tag_2::new_void_ptr(std::ptr::null_mut::<rt::c_void>(), Self::kEmptyTag)
    }
}

pub unsafe fn op_shl_MapRef(os: *mut ostream, set: ZoneCompactSet_MapRef) -> *mut ostream {
    let mut i: usize = 0;
    while i < set.size() {
        if i > 0 {
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
        }
        op_shl(os, set.at(i).base.base);
        i = i.wrapping_add(1);
    }
    os
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSet_MapRef_const_iterator {
    pub set_: *const ZoneCompactSet_MapRef,
    pub current_: usize,
}

impl ZoneCompactSet_MapRef_const_iterator {
    #[inline]
    pub unsafe fn op_deref(self) -> MapRef { (*self.set_).op_index(self.current_) }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.set_ == other.set_ && self.current_ == other.current_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current_ = (*this).current_.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn op_sub(self, other: Self) -> isize { self.current_.wrapping_sub(other.current_) as isize }

    #[inline]
    pub unsafe fn new(set: *const ZoneCompactSet_MapRef, current: usize) -> Self {
        Self { set_: set, current_: current }
    }
}

impl ZoneCompactSet_MapRef {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> ZoneCompactSet_MapRef_const_iterator {
        ZoneCompactSet_MapRef_const_iterator::new(this, 0)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> ZoneCompactSet_MapRef_const_iterator {
        ZoneCompactSet_MapRef_const_iterator::new(this, (*this).size())
    }
}
