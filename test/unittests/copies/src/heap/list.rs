// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/list.h

use crate::src::heap::list::List;
use crate::test_::unittests::heap::list_unittest::TestChunk;
use rt::{Place as _, Ptr, Text as _};

impl List<TestChunk> {
    #[inline]
    pub unsafe fn remove(&self, element: Ptr<TestChunk>) {
        // DCHECK(Contains(element));
        if self.back == element {
            self.m().back = element.list_node_mut().prev();
        }
        if self.front == element {
            self.m().front = element.list_node_mut().next_mut();
        }
        let next = element.list_node_mut().next_mut();
        let prev = element.list_node_mut().prev();
        if !next.is_null() {
            next.list_node_mut().set_prev(prev);
        }
        if !prev.is_null() {
            prev.list_node_mut().set_next(next);
        }
        element.list_node_mut().set_prev(Ptr::null());
        element.list_node_mut().set_next(Ptr::null());
        self.m().size = self.size.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn contains(&self, element: Ptr<TestChunk>) -> bool {
        let mut it = self.front;
        while !it.is_null() {
            if it == element {
                return true;
            }
            it = it.list_node().next();
        }
        false
    }

    #[inline]
    pub unsafe fn add_first_element(&self, element: Ptr<TestChunk>) {
        // DCHECK(!back);
        // DCHECK(!front);
        // DCHECK(!element->list_node().next());
        // DCHECK(!element->list_node().prev());
        element.list_node_mut().set_prev(Ptr::null());
        element.list_node_mut().set_next(Ptr::null());
        self.m().front = element;
        self.m().back = element;
    }

    #[inline]
    pub unsafe fn insert_after(&self, element: Ptr<TestChunk>, other: Ptr<TestChunk>) {
        let other_next = other.list_node_mut().next_mut();
        element.list_node_mut().set_next(other_next);
        element.list_node_mut().set_prev(other);
        other.list_node_mut().set_next(element);
        if !other_next.is_null() {
            other_next.list_node_mut().set_prev(element);
        } else {
            self.m().back = element;
        }
    }

    #[inline]
    pub unsafe fn insert_before(&self, element: Ptr<TestChunk>, other: Ptr<TestChunk>) {
        let other_prev = other.list_node_mut().prev();
        element.list_node_mut().set_next(other);
        element.list_node_mut().set_prev(other_prev);
        other.list_node_mut().set_prev(element);
        if !other_prev.is_null() {
            other_prev.list_node_mut().set_next(element);
        } else {
            self.m().front = element;
        }
    }
}
