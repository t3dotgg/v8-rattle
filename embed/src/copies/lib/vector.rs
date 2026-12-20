//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/comparison.h, third_party/libc++/src/include/__vector/erase.h, third_party/libc++/src/include/__vector/layout.h, third_party/libc++/src/include/__vector/vector.h, third_party/libc++/src/include/__vector/vector_bool.h
// What libv8.so has in another form than src/copies/lib/vector.rs, or alone.

use super::*;
use crate::lib::vector::VectorFn_4;

impl VectorTask {
    #[inline]
    pub unsafe fn __insert_with_size_task(
        this: *mut Self,
        __position: __wrap_iter<*const unique_ptr<Task, default_delete<Task>>>,
        __first: MoveIteratorTask,
        __last: MoveIteratorTask,
        __n: isize,
    ) -> __wrap_iter<*mut unique_ptr<Task, default_delete<Task>>> {
        let mut p = VectorLayoutTask::__begin_ptr_mut(&raw mut (*this).__layout).offset(sub_wrap_iter_ptr_wrap_iter::<
            unique_ptr<Task, default_delete<Task>>,
        >(
            __position,
            Self::begin_mut(this),
        ));
        if __n > 0 {
            if __n <= VectorLayoutTask::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = VectorLayoutTask::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<MoveIteratorTask>(__first, dx);
                    Self::__construct_at_end_first::<MoveIteratorTask, MoveIteratorTask>(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range_task(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_task(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_task(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_task(this, __first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<unique_ptr<Task, default_delete<Task>>>,
                    v = __split_buffer::<unique_ptr<Task, default_delete<Task>>>::new(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, VectorLayoutTask::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                        *VectorLayoutTask::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<unique_ptr<Task, default_delete<Task>>>::__construct_at_end_with_size_move_iterator::<
                    __wrap_iter<*mut unique_ptr<Task, default_delete<Task>>>,
                >(&raw mut v, __first, __n as usize);
                p = VectorLayoutTask::__relocate_with_pivot::<__split_buffer<unique_ptr<Task, default_delete<Task>>>>(
                    &raw mut (*this).__layout,
                    &raw mut v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl rt::Destroy for VectorCustomSpaceBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorCustomSpaceBase) { VectorCustomSpaceBase::destroy_custom_space_base(this) }
}

impl rt::Destroy for VectorTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTask) { VectorTask::destroy_task(this) }
}

impl rt::Destroy for VectorSearchMatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSearchMatch) { VectorSearchMatch::destroy_search_match(this) }
}

impl rt::Destroy for VectorDomain {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDomain) { VectorDomain::destroy_domain(this) }
}

impl rt::Destroy for VectorFn_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFn_4) { VectorFn_4::destroy(this) }
}
