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
// What libv8.so has in another form than lib/list.rs, or alone.

use super::*;
use crate::lib::memory::DestroyAt;

impl<_Tp: Copy> __list_imp<_Tp, allocator<_Tp>> {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<_Tp>)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits::<allocator<__list_node<_Tp>>>::destroy::<_, (), 0>(
            allocator::<__list_node<_Tp>> { _empty: 0, _of: PhantomData },
            __list_node::__get_value(__node),
        );
        __destroy_at::<_, (), (), 0>(__node);
        allocator_traits::deallocate(&raw mut (*this).__end as *mut allocator<__list_node<_Tp>>, __node, 1);
    }
}

impl<_Tp: Copy> list<_Tp, allocator<_Tp>> {
    pub unsafe fn pop_front(this: *mut Self)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"list:1394: libc++ Hardening assertion !empty() failed: list::pop_front() called with empty list\n"
                    .as_ptr()
            )
        );
        let n = (*this).base.__end.__next;
        __list_imp::<_Tp, allocator<_Tp>>::__unlink_nodes(n, n);
        (*this).base.__size = (*this).base.__size.wrapping_sub(1);
        __list_imp::<_Tp, allocator<_Tp>>::__delete_node(
            this as *mut __list_imp<_Tp, allocator<_Tp>>,
            __list_node_base::__as_node(n),
        );
    }
}
