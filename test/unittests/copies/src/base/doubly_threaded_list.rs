// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/doubly-threaded-list.h

use crate::src::base::doubly_threaded_list::DoublyThreadedListTraits;
use crate::test_::unittests::base::doubly_threaded_list_unittest::{
    DoublyThreadedListTestBasicTestTestTestBodyElem, DoublyThreadedListTestIteratorTestTestTestBodyElem,
};
use rt::{Place as _, Ptr, Text as _};

impl DoublyThreadedListTraits<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>> {
    #[inline]
    pub unsafe fn prev(
        t: Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>,
    ) -> Ptr<Ptr<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>> {
        t.prev()
    }

    #[inline]
    pub unsafe fn next(
        t: Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>,
    ) -> Ptr<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>> {
        t.next()
    }
}

impl DoublyThreadedListTraits<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>> {
    #[inline]
    pub unsafe fn prev(
        t: Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>,
    ) -> Ptr<Ptr<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>> {
        t.prev()
    }

    #[inline]
    pub unsafe fn next(
        t: Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>,
    ) -> Ptr<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>> {
        t.next()
    }
}
