// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-compact-set.h

use crate::lib::__algorithm::binary_search::binary_search;
use crate::lib::__algorithm::copy::__Cr_copy_T_T_T_128_8e2cf;
use crate::lib::__algorithm::lower_bound::__Cr_lower_bound_T_T_T_103_afb89;
use crate::src::base::pointer_with_payload::PointerWithPayload_void_Tag_2;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, kListTag, kSingletonTag};
use crate::test_::unittests::zone::zone_compact_set_unittest::{HandleLike, ZoneCompactSetTraits_HandleLike};

impl ZoneCompactSet<HandleLike> {
    #[inline]
    pub unsafe fn internal_at_usize_const_ca4ee(self, i: usize) -> HandleLike {
        if self.is_singleton() {
            return ZoneCompactSetTraits_HandleLike::PointerToHandle(self.singleton::<i32>());
        }
        ZoneCompactSetTraits_HandleLike::PointerToHandle(*(*self.list::<i32>()).at(i as i32 as usize))
    }

    #[inline]
    pub unsafe fn insert_HandleLike(this: *mut Self, handle: HandleLike, zone: *mut Zone) {
        let value = ZoneCompactSetTraits_HandleLike::HandleToPointer(handle);
        if (*this).is_empty() {
            (*this).data_ = PointerWithPayload_void_Tag_2::new_void_ptr_Tag(value as *mut rt::c_void, kSingletonTag);
        } else if (*this).is_singleton() {
            if (*this).singleton::<i32>() == value {
                return;
            }
            let list = Self::NewList::<i32>(this, 2, zone);
            if (*this).singleton::<i32>() < value {
                *(*list).op_index(0) = (*this).singleton::<i32>();
                *(*list).op_index(1) = value;
            } else {
                *(*list).op_index(0) = value;
                *(*list).op_index(1) = (*this).singleton::<i32>();
            }
            (*this).data_ = PointerWithPayload_void_Tag_2::new_void_ptr_Tag(list as *mut rt::c_void, kListTag);
        } else {
            let current_list = (*this).list::<i32>();
            let it = __Cr_lower_bound_T_T_T_103_afb89::<i32>(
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
            let new_list = Self::NewList::<i32>(this, (*current_list).size().wrapping_add(1), zone);
            let mut new_it = (*new_list).begin();
            new_it = __Cr_copy_T_T_T_128_8e2cf::<*mut i32>((*current_list).begin(), it, new_it);
            let v_1 = new_it;
            new_it = v_1.add(1);
            *v_1 = value;
            new_it = __Cr_copy_T_T_T_128_8e2cf::<*mut i32>(it, (*current_list).end(), new_it);
            (*this).data_ = PointerWithPayload_void_Tag_2::new_void_ptr_Tag(new_list as *mut rt::c_void, kListTag);
        }
    }

    #[inline]
    pub unsafe fn contains_HandleLike(self, handle: HandleLike) -> bool {
        if self.is_empty() {
            return false;
        }
        let pointer = ZoneCompactSetTraits_HandleLike::HandleToPointer(handle);
        if self.is_singleton() {
            return self.singleton::<i32>() == pointer;
        }
        let list = self.list::<i32>();
        binary_search::<i32>((*list).begin(), (*list).end(), &raw const pointer)
    }

    #[inline]
    pub unsafe fn remove_HandleLike(this: *mut Self, handle: HandleLike, zone: *mut Zone) {
        if (*this).is_empty() {
            return;
        }
        let pointer = ZoneCompactSetTraits_HandleLike::HandleToPointer(handle);
        if (*this).is_singleton() {
            if (*this).singleton::<i32>() == pointer {
                (*this).data_ = Self::EmptyValue();
            }
            return;
        }
        let current_list = (*this).list::<i32>();
        let found_it =
            __Cr_lower_bound_T_T_T_103_afb89::<i32>((*current_list).begin(), (*current_list).end(), &raw const pointer);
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
            (*this).data_ =
                PointerWithPayload_void_Tag_2::new_void_ptr_Tag(other_value as *mut rt::c_void, kSingletonTag);
            return;
        }
        // We need to copy the list to mutate it, so that trivial copies of the
        // data_ pointer don't observe changes to the list.
        let new_list = Self::NewList::<i32>(this, (*current_list).size().wrapping_sub(1), zone);
        let mut new_it = (*new_list).begin();
        new_it = __Cr_copy_T_T_T_128_8e2cf::<*mut i32>((*current_list).begin(), found_it, new_it);
        new_it = __Cr_copy_T_T_T_128_8e2cf::<*mut i32>(found_it.add(1), (*current_list).end(), new_it);
        (*this).data_ = PointerWithPayload_void_Tag_2::new_void_ptr_Tag(new_list as *mut rt::c_void, kListTag);
    }
}
