// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-compact-set.h

use crate::lib::algorithm::{binary_search, copy, lower_bound};
use crate::src::base::pointer_with_payload::{PointerWithPayloadVoidZoneCompactSetTag, eq};
use crate::src::base::vector::Vector;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSetTag};
use crate::test_::unittests::zone::zone_compact_set_unittest::{HandleLike, ZoneCompactSetTraitsHandleLike};

impl ZoneCompactSet<HandleLike> {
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
            return ZoneCompactSetTraitsHandleLike::pointer_to_handle(self.singleton::<i32>());
        }
        ZoneCompactSetTraitsHandleLike::pointer_to_handle(*(*self.list()).at(i as i32 as usize))
    }

    #[inline]
    pub unsafe fn insert(this: *mut Self, handle: HandleLike, zone: *mut Zone) {
        let value = ZoneCompactSetTraitsHandleLike::handle_to_pointer(handle);
        if (*this).is_empty() {
            (*this).data = PointerWithPayloadVoidZoneCompactSetTag::with_pointer_and_payload::<*mut rt::c_void>(
                value as *mut rt::c_void,
                ZoneCompactSetTag::SingletonTag,
            );
        } else if (*this).is_singleton() {
            if (*this).singleton::<i32>() == value {
                return;
            }
            let list = Self::new_list::<i32>(this, 2, zone);
            if (*this).singleton::<i32>() < value {
                *(*list).index(0) = (*this).singleton::<i32>();
                *(*list).index(1) = value;
            } else {
                *(*list).index(0) = value;
                *(*list).index(1) = (*this).singleton::<i32>();
            }
            (*this).data = PointerWithPayloadVoidZoneCompactSetTag::with_pointer_and_payload::<*mut rt::c_void>(
                list as *mut rt::c_void,
                ZoneCompactSetTag::ListTag,
            );
        } else {
            let current_list = (*this).list();
            let it = lower_bound::<*mut *mut i32, *mut i32>(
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
            // data pointer don't observe changes to the list.
            // TODO(leszeks): Avoid copying on every insertion by introducing some
            // concept of mutable/immutable/frozen/CoW sets.
            let new_list = Self::new_list::<i32>(this, (*current_list).size().wrapping_add(1), zone);
            let mut new_it = (*new_list).begin();
            new_it = copy::<*mut *mut i32, *mut *mut i32, *mut *mut i32>((*current_list).begin(), it, new_it);
            let v = new_it;
            new_it = v.add(1);
            *v = value;
            new_it = copy::<*mut *mut i32, *mut *mut i32, *mut *mut i32>(it, (*current_list).end(), new_it);
            (*this).data = PointerWithPayloadVoidZoneCompactSetTag::with_pointer_and_payload::<*mut rt::c_void>(
                new_list as *mut rt::c_void,
                ZoneCompactSetTag::ListTag,
            );
        }
    }

    #[inline]
    pub unsafe fn contains(self, other: Self) -> bool {
        if eq(self.data, other.data) {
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
        let list = self.list();
        if other.is_singleton() {
            return binary_search::<*mut *mut i32, *mut i32>((*list).begin(), (*list).end(), &other.singleton::<i32>());
        }
        // For each element in the `other` list, find the matching element in this
        // list. Since both lists are sorted, each search candidate will be larger
        // than the previous, and each found element will be the lower bound for
        // the search of the next element.
        let mut it = (*list).begin();
        let range = other.list();
        for at_1 in rt::each((*range).begin(), (*range).end()) {
            let pointer = *at_1 as *const i32;
            it = lower_bound::<*mut *mut i32, *const i32>(it, (*list).end(), &raw const pointer);
            if it == (*list).end() || *it as *const i32 != pointer {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn contains_handle(self, handle: HandleLike) -> bool {
        if self.is_empty() {
            return false;
        }
        let pointer = ZoneCompactSetTraitsHandleLike::handle_to_pointer(handle);
        if self.is_singleton() {
            return self.singleton::<i32>() == pointer;
        }
        let list = self.list();
        binary_search::<*mut *mut i32, *mut i32>((*list).begin(), (*list).end(), &raw const pointer)
    }

    #[inline]
    pub unsafe fn remove(this: *mut Self, handle: HandleLike, zone: *mut Zone) {
        if (*this).is_empty() {
            return;
        }
        let pointer = ZoneCompactSetTraitsHandleLike::handle_to_pointer(handle);
        if (*this).is_singleton() {
            if (*this).singleton::<i32>() == pointer {
                (*this).data = Self::empty_value();
            }
            return;
        }
        let current_list = (*this).list();
        let found_it =
            lower_bound::<*mut *mut i32, *mut i32>((*current_list).begin(), (*current_list).end(), &raw const pointer);
        if found_it == (*current_list).end() || *found_it != pointer {
            // Not in the list.
            return;
        }
        // Otherwise, lower_bound returned the location of the value.

        // Drop back down to singleton mode if the size will drops to 1 -- this is
        // needed to ensure that comparisons are correct. We never have to drop down
        // from list to zero size.
        if (*current_list).size() == 2 {
            let other_value: *mut i32 =
                if found_it == (*current_list).begin() { *(*current_list).at(1) } else { *(*current_list).at(0) };
            (*this).data = PointerWithPayloadVoidZoneCompactSetTag::with_pointer_and_payload::<*mut rt::c_void>(
                other_value as *mut rt::c_void,
                ZoneCompactSetTag::SingletonTag,
            );
            return;
        }
        // We need to copy the list to mutate it, so that trivial copies of the
        // data pointer don't observe changes to the list.
        let new_list = Self::new_list::<i32>(this, (*current_list).size().wrapping_sub(1), zone);
        let mut new_it = (*new_list).begin();
        new_it = copy::<*mut *mut i32, *mut *mut i32, *mut *mut i32>((*current_list).begin(), found_it, new_it);
        new_it = copy::<*mut *mut i32, *mut *mut i32, *mut *mut i32>(found_it.add(1), (*current_list).end(), new_it);
        (*this).data = PointerWithPayloadVoidZoneCompactSetTag::with_pointer_and_payload::<*mut rt::c_void>(
            new_list as *mut rt::c_void,
            ZoneCompactSetTag::ListTag,
        );
    }

    #[inline]
    pub unsafe fn is_singleton(self) -> bool {
        matches!(self.data.get_payload_zone_compact_set_tag(), ZoneCompactSetTag::SingletonTag)
    }

    #[inline]
    pub unsafe fn list(self) -> *const Vector<*mut i32> {
        self.data.get_pointer_with_known_payload(ZoneCompactSetTag::ListTag) as *const Vector<*mut i32>
    }
}

impl ZoneCompactSetTag {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn tag_handle_like(number: u32) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}
