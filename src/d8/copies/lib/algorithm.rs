//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy.h, third_party/libc++/src/include/__algorithm/copy_move_common.h, third_party/libc++/src/include/__algorithm/partial_sort.h, third_party/libc++/src/include/__algorithm/pop_heap.h, third_party/libc++/src/include/__algorithm/push_heap.h, third_party/libc++/src/include/__algorithm/sift_down.h, third_party/libc++/src/include/__algorithm/sort.h, third_party/libc++/src/include/__algorithm/sort_heap.h

use crate::imports::__libcpp_verbose_abort;
use crate::lib::algorithm::{
    IterOpsClassicAlgPolicy, LessVoid, UnwrapIterImplFalse, __copy_impl, __in_out_result, __make_heap, __partial_sort,
    __rewrap_iter, __rewrap_range, __unwrap_iter_2, __unwrap_iter_impl, __unwrap_range_2,
};
use crate::lib::iterator::__wrap_iter;
use crate::lib::string::string;
use crate::lib::utility::{make_pair, pair};
use crate::src::d8::copies::lib::iterator::ostream_iterator;
use crate::src::d8::d8::Counter;

impl __copy_impl {
    #[inline]
    pub unsafe fn call_string_ostream_iterator(
        self,
        mut __first: *mut string,
        __last: *mut string,
        mut __result: ostream_iterator,
    ) -> __in_out_result<*mut string, ostream_iterator> {
        while __first != __last {
            ostream_iterator::assign(ostream_iterator::deref(&raw mut __result), __first);
            __first = __first.add(1);
        }
        __in_out_result::<*mut string, ostream_iterator> { __in: __first, __out: __result }
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters(
    __first: __wrap_iter<*mut string>,
    __last: __wrap_iter<*mut string>,
    __out_first: ostream_iterator,
) -> __in_out_result<__wrap_iter<*mut string>, ostream_iterator> {
    let range = __unwrap_range_2::<__wrap_iter<*mut string>, *mut string, __unwrap_iter_impl<__wrap_iter<*mut string>>>(
        __first, __last,
    );
    let result = rt::zeroed!(__copy_impl).call_string_ostream_iterator(
        range.first,
        range.second,
        __unwrap_iter_2::<ostream_iterator, ostream_iterator, UnwrapIterImplFalse<ostream_iterator>>(__out_first),
    );
    __in_out_result::<__wrap_iter<*mut string>, ostream_iterator> {
        __in: __rewrap_range::<__wrap_iter<*mut string>, *mut string, __unwrap_iter_impl<__wrap_iter<*mut string>>>(
            __first,
            result.__in,
        ),
        __out: __rewrap_iter::<ostream_iterator, ostream_iterator, UnwrapIterImplFalse<ostream_iterator>>(
            __out_first,
            result.__out,
        ),
    }
}

#[inline]
pub unsafe fn __partial_sort_impl(
    __first: *mut pair<string, *mut Counter>,
    __middle: *mut pair<string, *mut Counter>,
    __last: *mut pair<string, *mut Counter>,
    __comp: *mut LessVoid,
) -> *mut pair<string, *mut Counter> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut pair<string, *mut Counter>>(__middle, __last);
    }
    __make_heap::<pair<string, *mut Counter>, LessVoid>(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(i, __first) {
            IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Counter>(i, __first);
            __sift_down(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __pop_heap(
    __first: *mut pair<string, *mut Counter>,
    mut __last: *mut pair<string, *mut Counter>,
    __comp: *mut LessVoid,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        rt::scoped!(pair<string, *mut Counter>, top = pair::<string, *mut Counter>::new_move(IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Counter>>(__first))); // create a hole at __first
        let mut hole = __floyd_sift_down(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            pair::<string, *mut Counter>::assign_move_pair_move(hole, &raw mut top);
        } else {
            pair::<string, *mut Counter>::assign_move_pair_move(
                hole,
                IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Counter>>(__last),
            );
            hole = hole.add(1);
            pair::<string, *mut Counter>::assign_move_pair_move(__last, &raw mut top);
            __sift_up(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __sift_up(
    __first: *mut pair<string, *mut Counter>,
    mut __last: *mut pair<string, *mut Counter>,
    __comp: *mut LessVoid,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let a = ptr as *const pair<string, *mut Counter>;
        __last = __last.sub(1);
        let a_2 = __last as *const pair<string, *mut Counter>;
        if (*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(a, a_2) {
            rt::scoped!(pair<string, *mut Counter>, t = pair::<string, *mut Counter>::new_move(IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Counter>>(__last)));
            loop {
                pair::<string, *mut Counter>::assign_move_pair_move(
                    __last,
                    IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Counter>>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(ptr, &raw const t) {
                    break;
                }
            }
            pair::<string, *mut Counter>::assign_move_pair_move(__last, &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn __sift_down(
    __first: *mut pair<string, *mut Counter>,
    __comp: *mut LessVoid,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(
            __first.offset(child),
            __first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(
        __first.offset(child),
        __first.offset(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    rt::scoped!(pair<string, *mut Counter>, top = pair::<string, *mut Counter>::new_move(IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Counter>>(__first.offset(__start))));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        pair::<string, *mut Counter>::assign_move_pair_move(
            __first.offset(__start),
            IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Counter>>(__first.offset(child)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(
                __first.offset(child),
                __first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp)
            .call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(__first.offset(child), &raw const top)
        {
            break;
        }
    }
    pair::<string, *mut Counter>::assign_move_pair_move(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __floyd_sift_down(
    __first: *mut pair<string, *mut Counter>,
    __comp: *mut LessVoid,
    __len: isize,
) -> *mut pair<string, *mut Counter> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(child_i, child_i.add(1))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        pair::<string, *mut Counter>::assign_move_pair_move(
            hole,
            IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Counter>>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

/// x <= y && y <= z
#[inline]
pub unsafe fn __sort3(
    __x: *mut pair<string, *mut Counter>,
    __y: *mut pair<string, *mut Counter>,
    __z: *mut pair<string, *mut Counter>,
    __c: *mut LessVoid,
) -> bool {
    // if x <= y
    if !(*__c).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(__y, __x) {
        // if y <= z
        if !(*__c).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(__z, __y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Counter>(__y, __z); // x <= z && y < z
        // if x > y
        if (*__c).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(__y, __x) {
            IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Counter>(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if (*__c).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(__z, __y) {
        IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Counter>(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Counter>(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if (*__c).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(__z, __y) {
        IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Counter>(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort4(
    __x1: *mut pair<string, *mut Counter>,
    __x2: *mut pair<string, *mut Counter>,
    __x3: *mut pair<string, *mut Counter>,
    __x4: *mut pair<string, *mut Counter>,
    __c: *mut LessVoid,
) {
    __sort3(__x1, __x2, __x3, __c);
    if (*__c).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(__x4, __x3) {
        IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Counter>(__x3, __x4);
        if (*__c).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(__x3, __x2) {
            IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Counter>(__x2, __x3);
            if (*__c).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(__x2, __x1) {
                IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Counter>(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5(
    __x1: *mut pair<string, *mut Counter>,
    __x2: *mut pair<string, *mut Counter>,
    __x3: *mut pair<string, *mut Counter>,
    __x4: *mut pair<string, *mut Counter>,
    __x5: *mut pair<string, *mut Counter>,
    __comp: *mut LessVoid,
) {
    __sort4(__x1, __x2, __x3, __x4, __comp);
    if (*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(__x5, __x4) {
        IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Counter>(__x4, __x5);
        if (*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(__x4, __x3) {
            IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Counter>(__x3, __x4);
            if (*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(__x3, __x2) {
                IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Counter>(__x2, __x3);
                if (*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(__x2, __x1) {
                    IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Counter>(__x1, __x2);
                }
            }
        }
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.
pub unsafe fn __insertion_sort(
    __first: *mut pair<string, *mut Counter>,
    __last: *mut pair<string, *mut Counter>,
    __comp: *mut LessVoid,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if (*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(i, j) {
            rt::scoped!(pair<string, *mut Counter>, t = pair::<string, *mut Counter>::new_move(IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Counter>>(i)));
            let mut k = j;
            j = i;
            loop {
                pair::<string, *mut Counter>::assign_move_pair_move(
                    j,
                    IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Counter>>(k),
                );
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let a = k as *const pair<string, *mut Counter>;
                    (*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(&raw const t, a)
                }) {
                    break;
                }
            }
            pair::<string, *mut Counter>::assign_move_pair_move(j, &raw mut t);
        }
        i = i.add(1);
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.  Insertion sort has two loops, outer and inner.
/// The implementation below has no bounds check (unguarded) for the inner loop.
/// Assumes that there is an element in the position (__first - 1) and that each
/// element in the input range is greater or equal to the element at __first - 1.
pub unsafe fn __insertion_sort_unguarded(
    __first: *mut pair<string, *mut Counter>,
    __last: *mut pair<string, *mut Counter>,
    __comp: *mut LessVoid,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if (*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(i, j) {
            rt::scoped!(pair<string, *mut Counter>, t = pair::<string, *mut Counter>::new_move(IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Counter>>(i)));
            let mut k = j;
            j = i;
            loop {
                pair::<string, *mut Counter>::assign_move_pair_move(
                    j,
                    IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Counter>>(k),
                );
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                k = k.sub(1);
                let a = k as *const pair<string, *mut Counter>;
                if !(*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(&raw const t, a) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            pair::<string, *mut Counter>::assign_move_pair_move(j, &raw mut t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_incomplete(
    __first: *mut pair<string, *mut Counter>,
    mut __last: *mut pair<string, *mut Counter>,
    __comp: *mut LessVoid,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            let a = __last as *const pair<string, *mut Counter>;
            if (*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(a, __first) {
                IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Counter>(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if (*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(i, j) {
            rt::scoped!(pair<string, *mut Counter>, t = pair::<string, *mut Counter>::new_move(IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Counter>>(i)));
            let mut k = j;
            j = i;
            loop {
                pair::<string, *mut Counter>::assign_move_pair_move(
                    j,
                    IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Counter>>(k),
                );
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let a = k as *const pair<string, *mut Counter>;
                    (*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(&raw const t, a)
                }) {
                    break;
                }
            }
            pair::<string, *mut Counter>::assign_move_pair_move(j, &raw mut t);
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

/// Partition [__first, __last) using the comparator __comp.  *__first has the
/// chosen pivot.  Elements that are equivalent are kept to the right of the
/// pivot.  Returns the iterator for the pivot and a bool value which is true if
/// the provided range is already sorted, false otherwise.  We assume that the
/// length of the range is at least three elements.
pub unsafe fn __partition_with_equals_on_right(
    mut __first: *mut pair<string, *mut Counter>,
    mut __last: *mut pair<string, *mut Counter>,
    __comp: *mut LessVoid,
) -> pair<*mut pair<string, *mut Counter>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::scoped!(pair<string, *mut Counter>, pivot = pair::<string, *mut Counter>::new_move(IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Counter>>(__first)));
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !(*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(__first, &raw const pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                let a = __last as *const pair<string, *mut Counter>;
                (*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(a, &raw const pivot)
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if (*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(__last, &raw const pivot)
            {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Counter>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !(*__comp)
                .call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(__first, &raw const pivot)
            {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if (*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(__last, &raw const pivot)
            {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        pair::<string, *mut Counter>::assign_move_pair_move(
            begin,
            IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Counter>>(pivot_pos),
        );
    }
    pair::<string, *mut Counter>::assign_move_pair_move(pivot_pos, &raw mut pivot);
    make_pair::<*mut pair<string, *mut Counter>, bool>(pivot_pos, already_partitioned)
}

/// Similar to the above function.  Elements equivalent to the pivot are put to
/// the left of the pivot.  Returns the iterator to the pivot element.
pub unsafe fn __partition_with_equals_on_left(
    mut __first: *mut pair<string, *mut Counter>,
    mut __last: *mut pair<string, *mut Counter>,
    __comp: *mut LessVoid,
) -> *mut pair<string, *mut Counter> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::scoped!(pair<string, *mut Counter>, pivot = pair::<string, *mut Counter>::new_move(IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Counter>>(__first)));
    if (*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(&raw const pivot, __last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if (*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(&raw const pivot, __first)
            {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !(*__comp)
                .call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(&raw const pivot, __first)
        {
        }
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !(*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(&raw const pivot, __last)
            {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Counter>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if (*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(&raw const pivot, __first)
            {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !(*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(&raw const pivot, __last)
            {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        pair::<string, *mut Counter>::assign_move_pair_move(
            begin,
            IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Counter>>(pivot_pos),
        );
    }
    pair::<string, *mut Counter>::assign_move_pair_move(pivot_pos, &raw mut pivot);
    __first
}

/// The main sorting function.  Implements introsort combined with other ideas:
///  - option of using block quick sort for partitioning,
///  - guarded and unguarded insertion sort for small lengths,
///  - Tuckey's ninther technique for computing the pivot,
///  - check on whether partition was not required.
/// The implementation is partly based on Orson Peters' pattern-defeating
/// quicksort, published at: <https://github.com/orlp/pdqsort>.
pub unsafe fn __introsort(
    mut __first: *mut pair<string, *mut Counter>,
    mut __last: *mut pair<string, *mut Counter>,
    __comp: *mut LessVoid,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                let a = __last as *const pair<string, *mut Counter>;
                if (*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(a, __first) {
                    IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Counter>(__first, __last);
                }
                return;
            }
            3 => {
                __sort3(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort::<pair<string, *mut Counter>, LessVoid>(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3(__first.offset(half_len - 1), __first.offset(half_len), __first.offset(half_len + 1), __comp);
            IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Counter>(__first, __first.offset(half_len));
        } else {
            __sort3(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost
            && !(*__comp).call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>(__first.sub(1), __first)
        {
            __first = __partition_with_equals_on_left(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete(__first, i, __comp);
            if __insertion_sort_incomplete(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

#[inline]
pub unsafe fn __sort_heap(
    __first: *mut pair<string, *mut Counter>,
    mut __last: *mut pair<string, *mut Counter>,
    __comp: *mut LessVoid,
) {
    let comp_ref = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n -= 1;
    }
}
