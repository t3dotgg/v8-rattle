// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-compact-set.h

use crate::lib::algorithm::binary_search;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSetTag};
use crate::test_::unittests::zone::zone_compact_set_unittest::{HandleLike, ZoneCompactSetTraitsHandleLike};
use rt::{Place as _, Ptr, Text as _};

impl ZoneCompactSet<HandleLike> {
    #[inline]
    pub unsafe fn size(self) -> usize {
        if self.is_empty() {
            return 0;
        }
        if self.is_singleton() {
            return 1;
        }
        self.list::<i32>().size()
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
        let list = self.list::<i32>();
        // DCHECK(std::is_sorted(list->begin(), list->end()));
        binary_search(list.begin(), list.end(), pointer.p())
    }

    #[inline]
    pub unsafe fn is_singleton(self) -> bool { matches!(self.data.get_payload(), ZoneCompactSetTag::SingletonTag) }
}

impl ZoneCompactSetTag {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw_handle_like(number: u32) -> Self {
        if number > Self::ListTag as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}
