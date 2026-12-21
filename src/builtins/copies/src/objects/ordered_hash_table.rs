// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/ordered-hash-table.h

use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::objects::Object;
use crate::src::objects::ordered_hash_table::{OrderedHashSet, OrderedHashTable};
use rt::{Place as _, Ptr, Text as _};

impl OrderedHashTable<OrderedHashSet, 1> {
    #[inline]
    pub unsafe fn number_of_elements_offset() -> i32 {
        <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(Self::number_of_elements_index::<
            { OrderedHashSet::PREFIX_SIZE },
        >())
    }
}
