// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-compact-set.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__algorithm::binary_search::binary_search;
use crate::lib::__algorithm::copy::__Cr_copy_T_T_T_128_8e2cf;
use crate::lib::__algorithm::equal::__Cr_equal_T_T_T_T_315_6a32d;
use crate::lib::__algorithm::lower_bound::{__Cr_lower_bound_T_T_T_103_2f093, __Cr_lower_bound_T_T_T_103_afb89};
use crate::lib::__algorithm::sort::sort_ObjectData_ptr_ptr;
use crate::lib::initializer_list::initializer_list;
use crate::src::base::pointer_with_payload::{PointerWithPayload_void_Tag_2, base_kPayloadMask_c993f};
use crate::src::base::vector::base_Vector_02473;
use crate::src::compiler::heap_refs::{MapRef, ObjectData, ZoneCompactSetTraits_MapRef, op_shl};
use crate::src::zone::zone::Zone;

/// A Zone-allocated set which has a compact encoding of zero and one values.
/// Two or more values will be stored as a sorted list, which is copied on write
/// to keep the ZoneCompactSet copy constructor trivial. Note that this means
/// that insertions past the first value will trigger an allocation and copy of
/// the existing elements -- ZoneCompactSet should be preferred for cases where
/// we mostly have only zero or one values.
///
/// T must be a Handle-like type with a specialization of ZoneCompactSetTraits.
/// In particular, it must be a trivial wrapper of a pointer to actual data --
/// ZoneCompactSet will store this pointer rather than the T type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSet<T> {
    pub data_: PointerWithPayload_void_Tag_2,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> ZoneCompactSet<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { data_: PointerWithPayload_void_Tag_2::base_new_T_68fc5(kEmptyTag), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn is_empty(self) -> bool {
        crate::src::base::pointer_with_payload::op_eq(self.data_, Self::EmptyValue())
    }

    #[inline]
    pub unsafe fn size<U: Copy>(self) -> usize {
        if self.is_empty() {
            return 0;
        }
        if self.is_singleton() {
            return 1;
        }
        (*self.list::<U>()).size()
    }

    #[inline]
    pub unsafe fn contains<U: Copy>(self, other: Self) -> bool {
        if crate::src::base::pointer_with_payload::op_eq(self.data_, other.data_) {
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
        let list = self.list::<U>();
        if other.is_singleton() {
            return binary_search::<U>((*list).begin(), (*list).end(), &other.singleton::<U>());
        }
        // For each element in the `other` list, find the matching element in this
        // list. Since both lists are sorted, each search candidate will be larger
        // than the previous, and each found element will be the lower bound for
        // the search of the next element.
        let mut it = (*list).begin();
        let range_1 = other.list::<U>();
        for at_1 in rt::each((*range_1).begin(), (*range_1).end()) {
            let pointer = *at_1 as *const U;
            it = __Cr_lower_bound_T_T_T_103_2f093::<U>(it, (*list).end(), &raw const pointer);
            if it == (*list).end() || *it as *const U != pointer {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn is_singleton(self) -> bool {
        self.data_.base_GetPayload_const_0d5eb::<{ base_kPayloadMask_c993f }>() == kSingletonTag
    }

    #[inline]
    pub unsafe fn list<U: Copy>(self) -> *const base_Vector_02473<*mut U> {
        self.data_.GetPointerWithKnownPayload::<rt::c_void>(kListTag) as *const base_Vector_02473<*mut U>
    }

    #[inline]
    pub unsafe fn singleton<U: Copy>(self) -> *mut U {
        self.data_.GetPointerWithKnownPayload::<rt::c_void>(kSingletonTag) as *mut U
    }

    #[inline]
    pub unsafe fn NewList<U: Copy>(this: *mut Self, size: usize, zone: *mut Zone) -> *mut base_Vector_02473<*mut U> {
        // We need to allocate both the List, and the backing store of the list, in
        // the zone, so that we have a List pointer and not an on-stack List (which
        // we can't use in the `data_` pointer).
        Zone::internal_New_T_102_41a51::<base_Vector_02473<*mut U>>(
            zone,
            base_Vector_02473::<*mut U>::new_T_usize(
                Zone::internal_AllocateArray_usize_115_76b27::<*mut U>(zone, size),
                size,
            ),
        )
    }

    #[inline]
    pub unsafe fn EmptyValue() -> PointerWithPayload_void_Tag_2 {
        PointerWithPayload_void_Tag_2::new_void_ptr_Tag(std::ptr::null_mut::<rt::c_void>(), kEmptyTag)
    }
}

impl ZoneCompactSet<MapRef> {
    #[inline]
    pub unsafe fn new_MapRef(handle: MapRef) -> Self {
        Self {
            data_: PointerWithPayload_void_Tag_2::new_void_ptr_Tag(
                ZoneCompactSetTraits_MapRef::HandleToPointer(handle) as *mut rt::c_void,
                kSingletonTag,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_initializer_list_MapRef(handles: initializer_list<MapRef>, zone: *mut Zone) -> Self {
        Self::new_const_MapRef_ptr_a2c6(handles.begin(), handles.end(), zone)
    }

    #[inline]
    pub unsafe fn new_const_MapRef_ptr_a2c6(first: *const MapRef, last: *const MapRef, zone: *mut Zone) -> Self {
        let mut this = Self { data_: PointerWithPayload_void_Tag_2::new(), _of: std::marker::PhantomData };
        let size: isize = rt::ptr_diff(last, first);
        if size == 0 {
            this.data_ = Self::EmptyValue();
        } else if size == 1 {
            this.data_ = PointerWithPayload_void_Tag_2::new_void_ptr_Tag(
                ZoneCompactSetTraits_MapRef::HandleToPointer(*first) as *mut rt::c_void,
                kSingletonTag,
            );
        } else {
            let list = Self::NewList::<ObjectData>(&raw mut this, size as usize, zone);
            let mut list_it = (*list).begin();
            let mut it = first;
            while it != last {
                *list_it = ZoneCompactSetTraits_MapRef::HandleToPointer(*it);
                list_it = list_it.add(1);
                it = it.add(1);
            }
            sort_ObjectData_ptr_ptr((*list).begin(), (*list).end());
            this.data_ = PointerWithPayload_void_Tag_2::new_void_ptr_Tag(list as *mut rt::c_void, kListTag);
        }
        this
    }

    #[inline]
    pub unsafe fn new_const_iterator_314e(
        first: ZoneCompactSet_MapRef_const_iterator,
        last: ZoneCompactSet_MapRef_const_iterator,
        zone: *mut Zone,
    ) -> Self {
        let mut this = Self { data_: PointerWithPayload_void_Tag_2::new(), _of: std::marker::PhantomData };
        let size = last.op_sub(first);
        if size == 0 {
            this.data_ = Self::EmptyValue();
        } else if size == 1 {
            this.data_ = PointerWithPayload_void_Tag_2::new_void_ptr_Tag(
                ZoneCompactSetTraits_MapRef::HandleToPointer(first.op_deref()) as *mut rt::c_void,
                kSingletonTag,
            );
        } else {
            let list = Self::NewList::<ObjectData>(&raw mut this, size as usize, zone);
            let mut list_it = (*list).begin();
            let mut it = first;
            while it.op_ne(last) {
                *list_it = ZoneCompactSetTraits_MapRef::HandleToPointer(it.op_deref());
                list_it = list_it.add(1);
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut it);
            }
            sort_ObjectData_ptr_ptr((*list).begin(), (*list).end());
            this.data_ = PointerWithPayload_void_Tag_2::new_void_ptr_Tag(list as *mut rt::c_void, kListTag);
        }
        this
    }

    #[inline]
    pub unsafe fn Clone_(this: *const Self, zone: *mut Zone) -> Self {
        Self::new_const_iterator_314e(Self::begin(this), Self::end(this), zone)
    }

    #[inline]
    pub unsafe fn internal_at_usize_const_2c610(self, i: usize) -> MapRef {
        if self.is_singleton() {
            return ZoneCompactSetTraits_MapRef::PointerToHandle(self.singleton::<ObjectData>());
        }
        ZoneCompactSetTraits_MapRef::PointerToHandle(*(*self.list::<ObjectData>()).at(i as i32 as usize))
    }

    #[inline]
    pub unsafe fn op_index(self, i: usize) -> MapRef { self.internal_at_usize_const_2c610(i) }

    #[inline]
    pub unsafe fn insert(this: *mut Self, handle: MapRef, zone: *mut Zone) {
        let value = ZoneCompactSetTraits_MapRef::HandleToPointer(handle);
        if (*this).is_empty() {
            (*this).data_ = PointerWithPayload_void_Tag_2::new_void_ptr_Tag(value as *mut rt::c_void, kSingletonTag);
        } else if (*this).is_singleton() {
            if (*this).singleton::<ObjectData>() == value {
                return;
            }
            let list = Self::NewList::<ObjectData>(this, 2, zone);
            if (*this).singleton::<ObjectData>() < value {
                *(*list).op_index(0) = (*this).singleton::<ObjectData>();
                *(*list).op_index(1) = value;
            } else {
                *(*list).op_index(0) = value;
                *(*list).op_index(1) = (*this).singleton::<ObjectData>();
            }
            (*this).data_ = PointerWithPayload_void_Tag_2::new_void_ptr_Tag(list as *mut rt::c_void, kListTag);
        } else {
            let current_list = (*this).list::<ObjectData>();
            let it = __Cr_lower_bound_T_T_T_103_afb89::<ObjectData>(
                (*current_list).begin(),
                (*current_list).end(),
                &raw const value,
            );
            if it != (*current_list).end() && *it == value {
                // Already in the list.
                return;
            }
            // Otherwise, lower_bound returned the insertion position to keep the list
            // sorted.
            // We need to copy the list to mutate it, so that trivial copies of the
            // data_ pointer don't observe changes to the list.
            // TODO(leszeks): Avoid copying on every insertion by introducing some
            // concept of mutable/immutable/frozen/CoW sets.
            let new_list = Self::NewList::<ObjectData>(this, (*current_list).size().wrapping_add(1), zone);
            let mut new_it = (*new_list).begin();
            new_it = __Cr_copy_T_T_T_128_8e2cf::<*mut ObjectData>((*current_list).begin(), it, new_it);
            let v_1 = new_it;
            new_it = v_1.add(1);
            *v_1 = value;
            new_it = __Cr_copy_T_T_T_128_8e2cf::<*mut ObjectData>(it, (*current_list).end(), new_it);
            (*this).data_ = PointerWithPayload_void_Tag_2::new_void_ptr_Tag(new_list as *mut rt::c_void, kListTag);
        }
    }

    #[inline]
    pub unsafe fn Union(this: *mut Self, other: *const Self, zone: *mut Zone) {
        let mut i: usize = 0;
        while i < (*other).size::<ObjectData>() {
            Self::insert(this, (*other).internal_at_usize_const_2c610(i), zone);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn contains_MapRef(this: *const Self, handle: MapRef) -> bool {
        if (*this).is_empty() {
            return false;
        }
        let pointer = ZoneCompactSetTraits_MapRef::HandleToPointer(handle);
        if (*this).is_singleton() {
            return (*this).singleton::<ObjectData>() == pointer;
        }
        let list = (*this).list::<ObjectData>();
        binary_search::<ObjectData>((*list).begin(), (*list).end(), &raw const pointer)
    }

    #[inline]
    pub unsafe fn remove(this: *mut Self, handle: MapRef, zone: *mut Zone) {
        if (*this).is_empty() {
            return;
        }
        let pointer = ZoneCompactSetTraits_MapRef::HandleToPointer(handle);
        if (*this).is_singleton() {
            if (*this).singleton::<ObjectData>() == pointer {
                (*this).data_ = Self::EmptyValue();
            }
            return;
        }
        let current_list = (*this).list::<ObjectData>();
        let found_it = __Cr_lower_bound_T_T_T_103_afb89::<ObjectData>(
            (*current_list).begin(),
            (*current_list).end(),
            &raw const pointer,
        );
        if found_it == (*current_list).end() || *found_it != pointer {
            // Not in the list.
            return;
        }
        // Otherwise, lower_bound returned the location of the value.

        // Drop back down to singleton mode if the size will drops to 1 -- this is
        // needed to ensure that comparisons are correct. We never have to drop down
        // from list to zero size.
        if (*current_list).size() == 2 {
            let other_value: *mut ObjectData =
                if found_it == (*current_list).begin() { *(*current_list).at(1) } else { *(*current_list).at(0) };
            (*this).data_ =
                PointerWithPayload_void_Tag_2::new_void_ptr_Tag(other_value as *mut rt::c_void, kSingletonTag);
            return;
        }
        // We need to copy the list to mutate it, so that trivial copies of the
        // data_ pointer don't observe changes to the list.
        let new_list = Self::NewList::<ObjectData>(this, (*current_list).size().wrapping_sub(1), zone);
        let mut new_it = (*new_list).begin();
        new_it = __Cr_copy_T_T_T_128_8e2cf::<*mut ObjectData>((*current_list).begin(), found_it, new_it);
        new_it = __Cr_copy_T_T_T_128_8e2cf::<*mut ObjectData>(found_it.add(1), (*current_list).end(), new_it);
        (*this).data_ = PointerWithPayload_void_Tag_2::new_void_ptr_Tag(new_list as *mut rt::c_void, kListTag);
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).data_ = Self::EmptyValue(); }

    #[inline]
    pub unsafe fn is_list(self) -> bool {
        self.data_.base_GetPayload_const_0d5eb::<{ base_kPayloadMask_c993f }>() == kListTag
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> ZoneCompactSet_MapRef_const_iterator {
        ZoneCompactSet_MapRef_const_iterator::new(this, 0)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> ZoneCompactSet_MapRef_const_iterator {
        ZoneCompactSet_MapRef_const_iterator::new(this, (*this).size::<ObjectData>())
    }
}

#[inline]
pub unsafe fn op_eq(lhs: ZoneCompactSet<MapRef>, rhs: ZoneCompactSet<MapRef>) -> bool {
    if crate::src::base::pointer_with_payload::op_eq(lhs.data_, rhs.data_) {
        return true;
    }
    if lhs.is_list() && rhs.is_list() {
        let lhs_list = lhs.list::<ObjectData>();
        let rhs_list = rhs.list::<ObjectData>();
        return __Cr_equal_T_T_T_T_315_6a32d::<*mut ObjectData>(
            (*lhs_list).begin(),
            (*lhs_list).end(),
            (*rhs_list).begin(),
            (*rhs_list).end(),
        );
    }
    false
}

#[inline]
pub unsafe fn op_ne(lhs: ZoneCompactSet<MapRef>, rhs: ZoneCompactSet<MapRef>) -> bool { !op_eq(lhs, rhs) }

#[inline]
pub unsafe fn hash_value(set: ZoneCompactSet<MapRef>) -> usize { set.data_.raw() }

pub type ZoneCompactSet_Tag = u32;
pub const kSingletonTag: ZoneCompactSet_Tag = 0;
pub const kEmptyTag: ZoneCompactSet_Tag = 1;
pub const kListTag: ZoneCompactSet_Tag = 2;

pub unsafe fn op_shl_MapRef(os: *mut ostream, set: ZoneCompactSet<MapRef>) -> *mut ostream {
    let mut i: usize = 0;
    while i < set.size::<ObjectData>() {
        if i > 0 {
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
        }
        op_shl(os, set.internal_at_usize_const_2c610(i).base.base);
        i += 1;
    }
    os
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSet_MapRef_const_iterator {
    pub set_: *const ZoneCompactSet<MapRef>,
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
    pub unsafe fn new(set: *const ZoneCompactSet<MapRef>, current: usize) -> Self {
        Self { set_: set, current_: current }
    }
}
