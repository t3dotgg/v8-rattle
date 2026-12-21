// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/list

use std::marker::PhantomData;
use crate::imports::__libcpp_verbose_abort;
use crate::lib::list::{__list_imp, __list_node, __list_node_base, list};
use crate::lib::memory::{AllocationGuardRootIndex, allocator, allocator_traits};
use crate::src::roots::roots::RootIndex;
use crate::src::snapshot::copies::lib::memory::__construct_at_root_index;
use rt::{Place as _, Ptr, Text as _};

impl __list_node<RootIndex> {
    #[inline]
    pub unsafe fn new_root_index(
        __prev: Ptr<__list_node_base<RootIndex>>,
        __next: Ptr<__list_node_base<RootIndex>>,
    ) -> Self {
        Self { base: __list_node_base::new(__prev, __next), __value: RootIndex::UndefinedValue }
    }
}

impl __list_imp<RootIndex, allocator<RootIndex>> {
    #[inline]
    pub unsafe fn __create_node_root_index(
        &self,
        __prev: Ptr<__list_node_base<RootIndex>>,
        __next: Ptr<__list_node_base<RootIndex>>,
        __args: Ptr<RootIndex>,
    ) -> Ptr<__list_node<RootIndex>> {
        rt::object!(
            guard = AllocationGuardRootIndex::construct(
                allocator::<__list_node<RootIndex>> { _empty: 0, _of: PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_root_index(guard.__get(), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node<RootIndex>>>::construct_with_arg::<_, Ptr<RootIndex>, _, _, 0, 0, false>(
            allocator::<__list_node<RootIndex>> { _empty: 0, _of: PhantomData },
            guard.__get().__get_value(),
            *__args,
        );
        guard.__release_ptr()
    }
}

impl list<RootIndex, allocator<RootIndex>> {
    #[inline]
    pub unsafe fn front(&self) -> Ptr<RootIndex> {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"list:832: libc++ Hardening assertion !empty() failed: list::front called on empty list\n".as_ptr()
                    as *mut i8
            )
        );
        self.__end.__next.__as_node().__get_value()
    }
}
