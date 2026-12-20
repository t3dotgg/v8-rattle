// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__tree

use crate::lib::__memory::allocator::{
    allocator_28b7, allocator_3c13, allocator_9f89, allocator___tree_node_Region_ptr_void_ptr,
    allocator___tree_node_string_void_ptr,
};
use crate::lib::__memory::allocator_traits::{
    allocator_traits_424e, allocator_traits_5304, allocator_traits_8784, allocator_traits_a5a6, allocator_traits_eb5f,
};
use crate::lib::__memory::construct_at::{__construct_at_1891, __construct_at_69d4};
use crate::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_0dba, __static_fancy_pointer_cast_113c, __static_fancy_pointer_cast_2605,
    __static_fancy_pointer_cast_6bf3, __static_fancy_pointer_cast_84ed, __static_fancy_pointer_cast_8b05,
    __static_fancy_pointer_cast_8c8e, __static_fancy_pointer_cast_b4e7, __static_fancy_pointer_cast_b863,
    __static_fancy_pointer_cast_c36d, __static_fancy_pointer_cast_c4f8, __static_fancy_pointer_cast_dd08,
    __static_fancy_pointer_cast_eac4, __static_fancy_pointer_cast_ef5d, pointer_traits_1d14, pointer_traits_ee1e,
};
use crate::lib::__memory::unique_ptr::{unique_ptr_83a8, unique_ptr_f54b};
use crate::lib::__type_traits::make_transparent::{
    __as_transparent_Region_ptr_AddressEndOrder_0, __as_transparent_Region_ptr_SizeAddressOrder_0,
    __as_transparent_string_fcb6,
};
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __lazy_compare_result_AddressEndOrder_40fc, __lazy_compare_result_SizeAddressOrder_1f28,
    __lazy_synth_three_way_comparator_AddressEndOrder_8c6d, __lazy_synth_three_way_comparator_SizeAddressOrder_5797,
};
use crate::lib::__utility::pair::{
    get_0_8344, get_1_a892, pair_1966, pair_5072, pair_552f, pair_const_string_4bbf, pair_const_string_string,
    pair_const_string_usize,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__utility::try_key_extraction::{
    __try_key_extraction_Region_ptr_4158, __try_key_extraction_Region_ptr_fa24, __try_key_extraction_string_Lambda_deda,
};
use crate::lib::map::{
    __lazy_synth_three_way_comparator_5aa3, __lazy_synth_three_way_comparator_eba7, __map_value_compare_string_e632,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{__Cr_tuple_string_ref_7c4f5, tuple};
use crate::src::base::region_allocator::{
    RegionAllocator_AddressEndOrder, RegionAllocator_Region, RegionAllocator_SizeAddressOrder,
};

// Returns:  true if __x is a left child of its parent, else false
// Precondition:  __x != nullptr.
#[inline]
pub unsafe fn __tree_is_left_child___tree_node_base_void_ptr_ptr(__x: *mut __tree_node_base_void_ptr) -> bool {
    __x == (*(*__x).__parent_).__left_
}

// Returns:  pointer to the left-most node under __x.
#[inline]
pub unsafe fn __tree_min___tree_node_base_void_ptr_ptr(
    mut __x: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    while !(*__x).base.__left_.is_null() {
        __x = (*__x).base.__left_;
    }
    __x
}

// Returns:  pointer to the right-most node under __x.
#[inline]
pub unsafe fn __tree_max___tree_node_base_void_ptr_ptr(
    mut __x: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    while !(*__x).__right_.is_null() {
        __x = (*__x).__right_;
    }
    __x
}

// Returns:  pointer to the next in-order node after __x.
pub unsafe fn __tree_next___tree_node_base_void_ptr_ptr(
    mut __x: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !(*__x).__right_.is_null() {
        return __tree_min___tree_node_base_void_ptr_ptr((*__x).__right_);
    }
    while !__tree_is_left_child___tree_node_base_void_ptr_ptr(__x) {
        __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(__x);
    }
    __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(__x)
}

// __tree_next_iter and __tree_prev_iter implement iteration through the tree. The order is as follows:
// left sub-tree -> node -> right sub-tree. When the right-most node of a sub-tree is reached, we walk up the tree until
// we find a node where we were in the left sub-tree. We are _always_ in a left sub-tree, since the __end_node_ points
// to the actual root of the tree through a __left_ pointer. Incrementing the end() pointer is UB, so we can assume that
// never happens.
#[inline]
pub unsafe fn __tree_next_iter_70f5(
    mut __x: *mut __tree_node_base_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !(*__x).__right_.is_null() {
        return __static_fancy_pointer_cast_b863(__tree_min___tree_node_base_void_ptr_ptr((*__x).__right_));
    }
    while !__tree_is_left_child___tree_node_base_void_ptr_ptr(__x) {
        __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(__x);
    }
    __static_fancy_pointer_cast_c4f8((*__x).__parent_)
}

// Returns:  pointer to the previous in-order node before __x.
// Note: __x may be the end node.
#[inline]
pub unsafe fn __tree_prev_iter_dacf(
    __x: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !(*__x).__left_.is_null() {
        return __tree_max___tree_node_base_void_ptr_ptr((*__x).__left_);
    }
    let mut xx = __static_fancy_pointer_cast_6bf3(__x);
    while __tree_is_left_child___tree_node_base_void_ptr_ptr(xx) {
        xx = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(xx);
    }
    __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(xx)
}

// Effects:  Makes __x->__right_ the subtree root with __x as its left child
//           while preserving in-order order.
pub unsafe fn __tree_left_rotate___tree_node_base_void_ptr_ptr(__x: *mut __tree_node_base_void_ptr) {
    let y = (*__x).__right_;
    (*__x).__right_ = (*y).base.__left_;
    if !(*__x).__right_.is_null() {
        __tree_node_base_void_ptr::__Cr___set_parent___tree_node_base_void_ptr_ptr_57b3b((*__x).__right_, __x);
    }
    (*y).__parent_ = (*__x).__parent_;
    if __tree_is_left_child___tree_node_base_void_ptr_ptr(__x) {
        (*(*__x).__parent_).__left_ = y;
    } else {
        (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(__x)).__right_ = y;
    }
    (*y).base.__left_ = __x;
    __tree_node_base_void_ptr::__Cr___set_parent___tree_node_base_void_ptr_ptr_57b3b(__x, y);
}

// Effects:  Makes __x->__left_ the subtree root with __x as its right child
//           while preserving in-order order.
pub unsafe fn __tree_right_rotate___tree_node_base_void_ptr_ptr(__x: *mut __tree_node_base_void_ptr) {
    let y = (*__x).base.__left_;
    (*__x).base.__left_ = (*y).__right_;
    if !(*__x).base.__left_.is_null() {
        __tree_node_base_void_ptr::__Cr___set_parent___tree_node_base_void_ptr_ptr_57b3b((*__x).base.__left_, __x);
    }
    (*y).__parent_ = (*__x).__parent_;
    if __tree_is_left_child___tree_node_base_void_ptr_ptr(__x) {
        (*(*__x).__parent_).__left_ = y;
    } else {
        (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(__x)).__right_ = y;
    }
    (*y).__right_ = __x;
    __tree_node_base_void_ptr::__Cr___set_parent___tree_node_base_void_ptr_ptr_57b3b(__x, y);
}

// Effects:  Rebalances __root after attaching __x to a leaf.
// Precondition:  __x has no children.
//                __x == __root or == a direct or indirect child of __root.
//                If __x were to be unlinked from __root (setting __root to
//                  nullptr if __root == __x), __tree_invariant(__root) == true.
// Postcondition: __tree_invariant(end_node->__left_) == true.  end_node->__left_
//                may be different than the value passed in as __root.
pub unsafe fn __tree_balance_after_insert___tree_node_base_void_ptr_ptr(
    __root: *mut __tree_node_base_void_ptr,
    mut __x: *mut __tree_node_base_void_ptr,
) {
    (*__x).__is_black_ = __x == __root;
    while __x != __root && !(*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(__x)).__is_black_ {
        // __x->__parent_ != __root because __x->__parent_->__is_black == false
        if __tree_is_left_child___tree_node_base_void_ptr_ptr(
            __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(__x),
        ) {
            let y = (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(
                __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(__x),
            ))
            .__right_;
            if !y.is_null() && !(*y).__is_black_ {
                __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(__x);
                (*__x).__is_black_ = true;
                __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(__x);
                (*__x).__is_black_ = __x == __root;
                (*y).__is_black_ = true;
            } else {
                if !__tree_is_left_child___tree_node_base_void_ptr_ptr(__x) {
                    __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(__x);
                    __tree_left_rotate___tree_node_base_void_ptr_ptr(__x);
                }
                __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(__x);
                (*__x).__is_black_ = true;
                __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(__x);
                (*__x).__is_black_ = false;
                __tree_right_rotate___tree_node_base_void_ptr_ptr(__x);
                break;
            }
        } else {
            let y_2 = (*(*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(__x)).__parent_).__left_;
            if !y_2.is_null() && !(*y_2).__is_black_ {
                __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(__x);
                (*__x).__is_black_ = true;
                __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(__x);
                (*__x).__is_black_ = __x == __root;
                (*y_2).__is_black_ = true;
            } else {
                if __tree_is_left_child___tree_node_base_void_ptr_ptr(__x) {
                    __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(__x);
                    __tree_right_rotate___tree_node_base_void_ptr_ptr(__x);
                }
                __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(__x);
                (*__x).__is_black_ = true;
                __x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(__x);
                (*__x).__is_black_ = false;
                __tree_left_rotate___tree_node_base_void_ptr_ptr(__x);
                break;
            }
        }
    }
}

// Precondition:  __z == __root or == a direct or indirect child of __root.
// Effects:  unlinks __z from the tree rooted at __root, rebalancing as needed.
// Postcondition: __tree_invariant(end_node->__left_) == true && end_node->__left_
//                nor any of its children refer to __z.  end_node->__left_
//                may be different than the value passed in as __root.
pub unsafe fn __tree_remove___tree_node_base_void_ptr_ptr(
    mut __root: *mut __tree_node_base_void_ptr,
    __z: *mut __tree_node_base_void_ptr,
) {
    // __z will be removed from the tree.  Client still needs to destruct/deallocate it
    // __y is either __z, or if __z has two children, __tree_next(__z).
    // __y will have at most one child.
    // __y will be the initial hole in the tree (make the hole at a leaf)
    let y: *mut __tree_node_base_void_ptr = if (*__z).base.__left_.is_null() || (*__z).__right_.is_null() {
        __z
    } else {
        __tree_next___tree_node_base_void_ptr_ptr(__z)
    };
    // __x is __y's possibly null single child
    let mut x: *mut __tree_node_base_void_ptr =
        if !(*y).base.__left_.is_null() { (*y).base.__left_ } else { (*y).__right_ };
    // __w is __x's possibly null uncle (will become __x's sibling)
    let mut w: *mut __tree_node_base_void_ptr = std::ptr::null_mut::<__tree_node_base_void_ptr>();
    // link __x to __y's parent, and find __w
    if !x.is_null() {
        (*x).__parent_ = (*y).__parent_;
    }
    if __tree_is_left_child___tree_node_base_void_ptr_ptr(y) {
        (*(*y).__parent_).__left_ = x;
        if y != __root {
            w = (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(y)).__right_;
        } else {
            __root = x;
        }
    } else {
        (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(y)).__right_ = x;
        // __y can't be root if it is a right child
        w = (*(*y).__parent_).__left_;
    }
    let removed_black = (*y).__is_black_;
    // If we didn't remove __z, do so now by splicing in __y for __z,
    //    but copy __z's color.  This does not impact __x or __w.
    if y != __z {
        // __z->__left_ != nulptr but __z->__right_ might == __x == nullptr
        (*y).__parent_ = (*__z).__parent_;
        if __tree_is_left_child___tree_node_base_void_ptr_ptr(__z) {
            (*(*y).__parent_).__left_ = y;
        } else {
            (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(y)).__right_ = y;
        }
        (*y).base.__left_ = (*__z).base.__left_;
        __tree_node_base_void_ptr::__Cr___set_parent___tree_node_base_void_ptr_ptr_57b3b((*y).base.__left_, y);
        (*y).__right_ = (*__z).__right_;
        if !(*y).__right_.is_null() {
            __tree_node_base_void_ptr::__Cr___set_parent___tree_node_base_void_ptr_ptr_57b3b((*y).__right_, y);
        }
        (*y).__is_black_ = (*__z).__is_black_;
        if __root == __z {
            __root = y;
        }
    }
    // There is no need to rebalance if we removed a red, or if we removed
    //     the last node.
    if removed_black && !__root.is_null() {
        // Rebalance:
        // __x has an implicit black color (transferred from the removed __y)
        //    associated with it, no matter what its color is.
        // If __x is __root (in which case it can't be null), it is supposed
        //    to be black anyway, and if it is doubly black, then the double
        //    can just be ignored.
        // If __x is red (in which case it can't be null), then it can absorb
        //    the implicit black just by setting its color to black.
        // Since __y was black and only had one child (which __x points to), __x
        //   is either red with no children, else null, otherwise __y would have
        //   different black heights under left and right pointers.
        // if (__x == __root || __x != nullptr && !__x->__is_black_)
        if !x.is_null() {
            (*x).__is_black_ = true;
        } else {
            //  Else __x isn't root, and is "doubly black", even though it may
            //     be null.  __w can not be null here, else the parent would
            //     see a black height >= 2 on the __x side and a black height
            //     of 1 on the __w side (__w must be a non-null black or a red
            //     with a non-null black child).
            loop {
                if !__tree_is_left_child___tree_node_base_void_ptr_ptr(w) {
                    if !(*w).__is_black_ {
                        (*w).__is_black_ = true;
                        (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(w)).__is_black_ = false;
                        __tree_left_rotate___tree_node_base_void_ptr_ptr(
                            __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(w),
                        );
                        // __x is still valid
                        // reset __root only if necessary
                        if __root == (*w).base.__left_ {
                            __root = w;
                        }
                        // reset sibling, and it still can't be null
                        w = (*(*w).base.__left_).__right_;
                    }
                    // __w->__is_black_ is now true, __w may have null children
                    if ((*w).base.__left_.is_null() || (*(*w).base.__left_).__is_black_)
                        && ((*w).__right_.is_null() || (*(*w).__right_).__is_black_)
                    {
                        (*w).__is_black_ = false;
                        x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(w);
                        // __x can no longer be null
                        if x == __root || !(*x).__is_black_ {
                            (*x).__is_black_ = true;
                            break;
                        }
                        // reset sibling, and it still can't be null
                        w = if __tree_is_left_child___tree_node_base_void_ptr_ptr(x) {
                            (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(x)).__right_
                        } else {
                            (*(*x).__parent_).__left_
                        };
                    } else {
                        if (*w).__right_.is_null() || (*(*w).__right_).__is_black_ {
                            // __w left child is non-null and red
                            (*(*w).base.__left_).__is_black_ = true;
                            (*w).__is_black_ = false;
                            __tree_right_rotate___tree_node_base_void_ptr_ptr(w);
                            // __w is known not to be root, so root hasn't changed
                            // reset sibling, and it still can't be null
                            w = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(w);
                        }
                        // __w has a right red child, left child may be null
                        (*w).__is_black_ =
                            (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(w)).__is_black_;
                        (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(w)).__is_black_ = true;
                        (*(*w).__right_).__is_black_ = true;
                        __tree_left_rotate___tree_node_base_void_ptr_ptr(
                            __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(w),
                        );
                        break;
                    }
                } else {
                    if !(*w).__is_black_ {
                        (*w).__is_black_ = true;
                        (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(w)).__is_black_ = false;
                        __tree_right_rotate___tree_node_base_void_ptr_ptr(
                            __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(w),
                        );
                        // __x is still valid
                        // reset __root only if necessary
                        if __root == (*w).__right_ {
                            __root = w;
                        }
                        // reset sibling, and it still can't be null
                        w = (*(*w).__right_).base.__left_;
                    }
                    // __w->__is_black_ is now true, __w may have null children
                    if ((*w).base.__left_.is_null() || (*(*w).base.__left_).__is_black_)
                        && ((*w).__right_.is_null() || (*(*w).__right_).__is_black_)
                    {
                        (*w).__is_black_ = false;
                        x = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(w);
                        // __x can no longer be null
                        if !(*x).__is_black_ || x == __root {
                            (*x).__is_black_ = true;
                            break;
                        }
                        // reset sibling, and it still can't be null
                        w = if __tree_is_left_child___tree_node_base_void_ptr_ptr(x) {
                            (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(x)).__right_
                        } else {
                            (*(*x).__parent_).__left_
                        };
                    } else {
                        if (*w).base.__left_.is_null() || (*(*w).base.__left_).__is_black_ {
                            // __w right child is non-null and red
                            (*(*w).__right_).__is_black_ = true;
                            (*w).__is_black_ = false;
                            __tree_left_rotate___tree_node_base_void_ptr_ptr(w);
                            // __w is known not to be root, so root hasn't changed
                            // reset sibling, and it still can't be null
                            w = __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(w);
                        }
                        // __w has a left red child, right child may be null
                        (*w).__is_black_ =
                            (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(w)).__is_black_;
                        (*__tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(w)).__is_black_ = true;
                        (*(*w).base.__left_).__is_black_ = true;
                        __tree_right_rotate___tree_node_base_void_ptr_ptr(
                            __tree_node_base_void_ptr::__Cr___parent_unsafe_const_b7f2e(w),
                        );
                        break;
                    }
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_end_node___tree_node_base_void_ptr_ptr {
    pub __left_: *mut __tree_node_base_void_ptr,
}

impl __tree_end_node___tree_node_base_void_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_new_292ee() -> Self { Self { __left_: std::ptr::null_mut::<__tree_node_base_void_ptr>() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_base_void_ptr {
    pub base: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __right_: *mut __tree_node_base_void_ptr,
    pub __parent_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __is_black_: bool,
}

impl __tree_node_base_void_ptr {
    #[inline]
    pub unsafe fn __Cr___parent_unsafe_const_b7f2e(this: *const Self) -> *mut Self {
        __static_fancy_pointer_cast_6bf3((*this).__parent_)
    }

    #[inline]
    pub unsafe fn __Cr___set_parent___tree_node_base_void_ptr_ptr_57b3b(this: *mut Self, __p: *mut Self) {
        (*this).__parent_ = __static_fancy_pointer_cast_b863(__p);
    }

    #[inline]
    pub unsafe fn __Cr_new_4c43c() -> Self {
        Self {
            base: __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee(),
            __right_: std::ptr::null_mut::<Self>(),
            __parent_: std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>(),
            __is_black_: false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_7f6d {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_6122 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_4bbf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_2ade {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_string_void_ptr {
    pub base: __tree_node_base_void_ptr,
    pub __value_: string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_Region_ptr_void_ptr {
    pub base: __tree_node_base_void_ptr,
    pub __value_: *mut RegionAllocator_Region,
}

impl __tree_node_7f6d {
    #[inline]
    pub unsafe fn __Cr___get_value_b6dfa(this: *mut Self) -> *mut pair_const_string_string { &raw mut (*this).__value_ }
}

impl __tree_node_6122 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_4bbf { &raw mut (*this).__value_ }
}

impl __tree_node_2ade {
    #[inline]
    pub unsafe fn __Cr___get_value_6bcbc(this: *mut Self) -> *mut pair_const_string_usize { &raw mut (*this).__value_ }
}

impl __tree_node_string_void_ptr {
    #[inline]
    pub unsafe fn __Cr___get_value_cbe4f(this: *mut Self) -> *mut string { &raw mut (*this).__value_ }
}

impl __tree_node_Region_ptr_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut *mut RegionAllocator_Region { &raw mut (*this).__value_ }
}

impl __tree_node_6122 {
    #[inline]
    pub unsafe fn ctor_ec05(
        this: *mut Self,
        __na: allocator_9f89,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_7c4f5,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_8784::construct_2862(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_Region_ptr_void_ptr {
    #[inline]
    pub unsafe fn ctor_867e(
        this: *mut Self,
        __na: allocator___tree_node_Region_ptr_void_ptr,
        __args: *mut RegionAllocator_Region,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_424e::construct_Region_ptr_Region_ptr_ref_0(__na, Self::__get_value(this), __args);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_de30 {
    pub __na_: *mut allocator_3c13,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_659f {
    pub __na_: *mut allocator_9f89,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_f96f {
    pub __na_: *mut allocator_28b7,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_ed72 {
    pub __na_: *mut allocator___tree_node_string_void_ptr,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_a339 {
    pub __na_: *mut allocator___tree_node_Region_ptr_void_ptr,
    pub __value_constructed: bool,
}

impl __tree_node_destructor_659f {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_9f89, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_a339 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator___tree_node_Region_ptr_void_ptr, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_de30 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_7f6d) {
        if (*this).__value_constructed {
            allocator_traits_eb5f::__Cr_destroy_pair_const_string_string_0_allocator_3c13_ref_pair_const_string_string_ptr_a5786(*(*this).__na_, __tree_node_7f6d::__Cr___get_value_b6dfa(__p));
        }
        if !__p.is_null() {
            allocator_traits_eb5f::__Cr_deallocate_allocator_3c13_ref___tree_node_7f6d_ptr_usize_b3e9a(
                (*this).__na_,
                __p,
                1,
            );
        }
    }
}

impl __tree_node_destructor_659f {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_6122) {
        if (*this).__value_constructed {
            allocator_traits_8784::destroy_84e4(*(*this).__na_, __tree_node_6122::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_8784::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_f96f {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_2ade) {
        if (*this).__value_constructed {
            allocator_traits_a5a6::__Cr_destroy_pair_const_string_usize_0_allocator_28b7_ref_pair_const_string_usize_ptr__4b041(*(*this).__na_, __tree_node_2ade::__Cr___get_value_6bcbc(__p));
        }
        if !__p.is_null() {
            allocator_traits_a5a6::__Cr_deallocate_allocator_28b7_ref___tree_node_2ade_ptr_usize_6b5d3(
                (*this).__na_,
                __p,
                1,
            );
        }
    }
}

impl __tree_node_destructor_ed72 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_string_void_ptr) {
        if (*this).__value_constructed {
            allocator_traits_5304::__Cr_destroy_string_0_allocator___tree_node_string_void_ptr_ref_strin_95e2f(
                *(*this).__na_,
                __tree_node_string_void_ptr::__Cr___get_value_cbe4f(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_5304::__Cr_deallocate_allocator___tree_node_string_void_ptr_ref___tre_5808c(
                (*this).__na_,
                __p,
                1,
            );
        }
    }
}

impl __tree_node_destructor_a339 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_Region_ptr_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_424e::deallocate((*this).__na_, __p, 1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_98de {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_f3e2 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_846b {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_string_d3f1 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_Region_ptr_6d94 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

impl __tree_iterator_f3e2 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_4bbf {
        __tree_node_6122::__get_value(Self::__get_np(this))
    }

    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_4bbf {
        pointer_traits_1d14::pointer_to(__tree_node_6122::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_Region_ptr_6d94 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

#[inline]
pub unsafe fn op_eq(__x: __tree_iterator_f3e2, __y: __tree_iterator_f3e2) -> bool { __x.__ptr_ == __y.__ptr_ }

#[inline]
pub unsafe fn op_ne(__x: __tree_iterator_f3e2, __y: __tree_iterator_f3e2) -> bool { !op_eq(__x, __y) }

impl __tree_iterator_f3e2 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_6122) -> Self { Self { __ptr_: __static_fancy_pointer_cast_eac4(__p) } }
}

impl __tree_iterator_Region_ptr_6d94 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_Region_ptr_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_b4e7(__p) }
    }
}

impl __tree_iterator_f3e2 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_Region_ptr_6d94 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_f3e2 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_6122 {
        __static_fancy_pointer_cast_2605((*this).__ptr_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_4a92 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_string_3d7e {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_Region_ptr_f53d {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

impl __tree_const_iterator_Region_ptr_f53d {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_Region_ptr_6d94) -> Self { Self { __ptr_: __p.__ptr_ } }

    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const *mut RegionAllocator_Region {
        __tree_node_Region_ptr_void_ptr::__get_value(Self::__get_np(this))
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }

    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __static_fancy_pointer_cast_b863(__tree_prev_iter_dacf((*this).__ptr_));
        this
    }
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_Region_ptr_f53d_ref(
    __x: __tree_const_iterator_Region_ptr_f53d,
    __y: __tree_const_iterator_Region_ptr_f53d,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_Region_ptr_f53d_ref(
    __x: __tree_const_iterator_Region_ptr_f53d,
    __y: __tree_const_iterator_Region_ptr_f53d,
) -> bool {
    !op_eq___tree_const_iterator_Region_ptr_f53d_ref(__x, __y)
}

impl __tree_const_iterator_Region_ptr_f53d {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }

    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_Region_ptr_void_ptr {
        __static_fancy_pointer_cast_ef5d((*this).__ptr_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2d39 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_ae29 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_6eee {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_string_f36e {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_Region_ptr_aff2 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_Region_ptr_83a4 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl __tree_ae29 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_Region_ptr_aff2 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_Region_ptr_83a4 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __Cr___end_node_const_f5cb5(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_ae29 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_6eee {
    #[inline]
    pub unsafe fn __Cr___end_node_const_196a4(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __Cr___end_node_const_21a4c(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_Region_ptr_aff2 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_Region_ptr_83a4 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_ae29 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_9f89 { this as *mut allocator_9f89 }
}

impl __tree_Region_ptr_aff2 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___tree_node_Region_ptr_void_ptr {
        this as *mut allocator___tree_node_Region_ptr_void_ptr
    }
}

impl __tree_Region_ptr_83a4 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___tree_node_Region_ptr_void_ptr {
        this as *mut allocator___tree_node_Region_ptr_void_ptr
    }
}

impl __tree_ae29 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_e632 {
        this as *mut __map_value_compare_string_e632
    }
}

impl __tree_Region_ptr_aff2 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut RegionAllocator_AddressEndOrder {
        this as *mut RegionAllocator_AddressEndOrder
    }
}

impl __tree_Region_ptr_83a4 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut RegionAllocator_SizeAddressOrder {
        this as *mut RegionAllocator_SizeAddressOrder
    }
}

impl __tree_Region_ptr_aff2 {
    #[inline]
    pub unsafe fn value_comp_const(this: *const Self) -> *const RegionAllocator_AddressEndOrder {
        this as *const RegionAllocator_AddressEndOrder
    }
}

impl __tree_Region_ptr_83a4 {
    #[inline]
    pub unsafe fn value_comp_const(this: *const Self) -> *const RegionAllocator_SizeAddressOrder {
        this as *const RegionAllocator_SizeAddressOrder
    }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __Cr___root_const_8eb17(this: *const Self) -> *mut __tree_node_7f6d {
        __static_fancy_pointer_cast_113c((*Self::__Cr___end_node_const_f5cb5(this)).__left_)
    }
}

impl __tree_ae29 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_6122 {
        __static_fancy_pointer_cast_0dba((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_6eee {
    #[inline]
    pub unsafe fn __Cr___root_const_39448(this: *const Self) -> *mut __tree_node_2ade {
        __static_fancy_pointer_cast_c36d((*Self::__Cr___end_node_const_196a4(this)).__left_)
    }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __Cr___root_const_54f0e(this: *const Self) -> *mut __tree_node_string_void_ptr {
        __static_fancy_pointer_cast_8c8e((*Self::__Cr___end_node_const_21a4c(this)).__left_)
    }
}

impl __tree_Region_ptr_aff2 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_Region_ptr_void_ptr {
        __static_fancy_pointer_cast_dd08((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_Region_ptr_83a4 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_Region_ptr_void_ptr {
        __static_fancy_pointer_cast_dd08((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_ae29 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_Region_ptr_aff2 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_Region_ptr_83a4 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_ae29 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_e632) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_Region_ptr_aff2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: RegionAllocator_AddressEndOrder) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_Region_ptr_83a4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: RegionAllocator_SizeAddressOrder) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __Cr_dtor_569d5(this: *mut Self) {
        Self::__Cr_destroy___tree_node_7f6d_ptr_b7f0f(this, Self::__Cr___root_const_8eb17(this));
    }
}

impl __tree_6eee {
    #[inline]
    pub unsafe fn __Cr_dtor_a95f6(this: *mut Self) {
        Self::__Cr_destroy___tree_node_2ade_ptr_818d7(this, Self::__Cr___root_const_39448(this));
    }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __Cr_dtor_4c8de(this: *mut Self) {
        Self::__Cr_destroy___tree_node_string_void_ptr_ptr_53109(this, Self::__Cr___root_const_54f0e(this));
    }
}

impl __tree_Region_ptr_aff2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_Region_ptr_83a4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_Region_ptr_aff2 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_Region_ptr_6d94 {
        __tree_iterator_Region_ptr_6d94::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __tree_const_iterator_Region_ptr_f53d {
        __tree_const_iterator_Region_ptr_f53d::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            (*this).__begin_node_,
        )
    }
}

impl __tree_Region_ptr_83a4 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_Region_ptr_f53d {
        __tree_const_iterator_Region_ptr_f53d::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            (*this).__begin_node_,
        )
    }
}

impl __tree_ae29 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_f3e2 {
        __tree_iterator_f3e2::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_Region_ptr_aff2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_Region_ptr_6d94 {
        __tree_iterator_Region_ptr_6d94::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_Region_ptr_83a4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_Region_ptr_6d94 {
        __tree_iterator_Region_ptr_6d94::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_Region_ptr_aff2 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_Region_ptr_f53d {
        __tree_const_iterator_Region_ptr_f53d::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__end_node_const(this),
        )
    }
}

impl __tree_Region_ptr_83a4 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_Region_ptr_f53d {
        __tree_const_iterator_Region_ptr_f53d::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__end_node_const(this),
        )
    }
}

impl __tree_ae29 {
    #[inline]
    pub unsafe fn __emplace_unique_c497(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_7c4f5,
        __args_3: *mut tuple,
    ) -> pair_5072 {
        __try_key_extraction_string_Lambda_deda(
            __tree_ae29___emplace_unique_c497_Lambda_1078 { this_: this },
            __tree_ae29___emplace_unique_c497_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_Region_ptr_aff2 {
    #[inline]
    pub unsafe fn __emplace_unique_Region_ptr_ref(
        this: *mut Self,
        __args: *const *mut RegionAllocator_Region,
    ) -> pair_1966 {
        __try_key_extraction_Region_ptr_fa24(
            __tree_Region_ptr_aff2___emplace_unique_Region_ptr_ref_Lambda_1078 { this_: this },
            __tree_Region_ptr_aff2___emplace_unique_Region_ptr_ref_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_Region_ptr_83a4 {
    #[inline]
    pub unsafe fn __emplace_unique_Region_ptr_ref(
        this: *mut Self,
        __args: *const *mut RegionAllocator_Region,
    ) -> pair_1966 {
        __try_key_extraction_Region_ptr_4158(
            __tree_Region_ptr_83a4___emplace_unique_Region_ptr_ref_Lambda_1078 { this_: this },
            __tree_Region_ptr_83a4___emplace_unique_Region_ptr_ref_Lambda_1090 { this_: this },
            __args,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_ae29___emplace_unique_c497_Lambda_1078 {
    pub this_: *mut __tree_ae29,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_Region_ptr_83a4___emplace_unique_Region_ptr_ref_Lambda_1078 {
    pub this_: *mut __tree_Region_ptr_83a4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_Region_ptr_aff2___emplace_unique_Region_ptr_ref_Lambda_1078 {
    pub this_: *mut __tree_Region_ptr_aff2,
}

impl __tree_ae29___emplace_unique_c497_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_7c4f5,
        __args2_4: *mut tuple,
    ) -> pair_5072 {
        let mut parts = __tree_ae29::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_0dba(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_ae29::__construct_node_0d14((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_ae29::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_8b05(unique_ptr_83a8::get(&raw const h)),
            );
            r = unique_ptr_83a8::release(&raw mut h);
            inserted = true;
        }
        pair_5072::new_8a08(__tree_iterator_f3e2::new(r), inserted)
    }
}

impl __tree_Region_ptr_aff2___emplace_unique_Region_ptr_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *mut RegionAllocator_Region,
        __args2: *const *mut RegionAllocator_Region,
    ) -> pair_1966 {
        let mut parts = __tree_Region_ptr_aff2::__find_equal_Region_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_dd08(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_Region_ptr_aff2::__construct_node_Region_ptr_ref((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_Region_ptr_aff2::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_84ed(unique_ptr_f54b::get(&raw const h)),
            );
            r = unique_ptr_f54b::release(&raw mut h);
            inserted = true;
        }
        pair_1966::new_055a(__tree_iterator_Region_ptr_6d94::new(r), inserted)
    }
}

impl __tree_Region_ptr_83a4___emplace_unique_Region_ptr_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *mut RegionAllocator_Region,
        __args2: *const *mut RegionAllocator_Region,
    ) -> pair_1966 {
        let mut parts = __tree_Region_ptr_83a4::__find_equal_Region_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_dd08(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_Region_ptr_83a4::__construct_node_Region_ptr_ref((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_Region_ptr_83a4::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_84ed(unique_ptr_f54b::get(&raw const h)),
            );
            r = unique_ptr_f54b::release(&raw mut h);
            inserted = true;
        }
        pair_1966::new_055a(__tree_iterator_Region_ptr_6d94::new(r), inserted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_ae29___emplace_unique_c497_Lambda_1090 {
    pub this_: *mut __tree_ae29,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_Region_ptr_83a4___emplace_unique_Region_ptr_ref_Lambda_1090 {
    pub this_: *mut __tree_Region_ptr_83a4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_Region_ptr_aff2___emplace_unique_Region_ptr_ref_Lambda_1090 {
    pub this_: *mut __tree_Region_ptr_aff2,
}

impl __tree_ae29 {
    #[inline]
    pub unsafe fn find_string_view(this: *mut Self, __key: *const string_view) -> __tree_iterator_f3e2 {
        let mut parts = Self::__find_equal_string_view(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_f3e2::new(__static_fancy_pointer_cast_0dba(*match_))
    }
}

impl __tree_Region_ptr_83a4 {
    #[inline]
    pub unsafe fn find_Region_ptr(
        this: *mut Self,
        __key: *const *mut RegionAllocator_Region,
    ) -> __tree_iterator_Region_ptr_6d94 {
        let mut parts = Self::__find_equal_Region_ptr(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_Region_ptr_6d94::new(__static_fancy_pointer_cast_dd08(*match_))
    }
}

impl __tree_Region_ptr_aff2 {
    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_0_Region_ptr(
        this: *const Self,
        __v: *const *mut RegionAllocator_Region,
    ) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        let mut rt_ = Self::__root(this);
        let mut result = Self::__end_node_const(this);
        let comp = __lazy_synth_three_way_comparator_AddressEndOrder_8c6d::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_AddressEndOrder_8c6d::call(
                &raw const comp,
                __v,
                __tree_node_Region_ptr_void_ptr::__get_value(rt_),
            );
            if __lazy_compare_result_AddressEndOrder_40fc::__less(&raw const comp_res) {
                result = __static_fancy_pointer_cast_b4e7(rt_);
                rt_ = __static_fancy_pointer_cast_dd08((*rt_).base.base.__left_);
            } else if __lazy_compare_result_AddressEndOrder_40fc::__greater(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast_dd08((*rt_).base.__right_);
            } else {
                return if !(*rt_).base.__right_.is_null() {
                    __static_fancy_pointer_cast_b863(__tree_min___tree_node_base_void_ptr_ptr((*rt_).base.__right_))
                } else {
                    result
                };
            }
        }
        result
    }
}

impl __tree_Region_ptr_83a4 {
    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_1_Region_ptr(
        this: *const Self,
        __v: *const *mut RegionAllocator_Region,
    ) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        let mut rt_ = Self::__root(this);
        let mut result = Self::__end_node_const(this);
        let comp = __lazy_synth_three_way_comparator_SizeAddressOrder_5797::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_SizeAddressOrder_5797::call(
                &raw const comp,
                __v,
                __tree_node_Region_ptr_void_ptr::__get_value(rt_),
            );
            if __lazy_compare_result_SizeAddressOrder_1f28::__less(&raw const comp_res) {
                result = __static_fancy_pointer_cast_b4e7(rt_);
                rt_ = __static_fancy_pointer_cast_dd08((*rt_).base.base.__left_);
            } else if __lazy_compare_result_SizeAddressOrder_1f28::__greater(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast_dd08((*rt_).base.__right_);
            } else {
                return __static_fancy_pointer_cast_b4e7(rt_);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __lower_bound_unique_Region_ptr(
        this: *mut Self,
        __v: *const *mut RegionAllocator_Region,
    ) -> __tree_iterator_Region_ptr_6d94 {
        __tree_iterator_Region_ptr_6d94::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__lower_upper_bound_unique_impl_1_Region_ptr(this, __v),
        )
    }
}

impl __tree_Region_ptr_aff2 {
    #[inline]
    pub unsafe fn __upper_bound_unique_Region_ptr(
        this: *mut Self,
        __v: *const *mut RegionAllocator_Region,
    ) -> __tree_iterator_Region_ptr_6d94 {
        __tree_iterator_Region_ptr_6d94::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__lower_upper_bound_unique_impl_0_Region_ptr(this, __v),
        )
    }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __Cr_destroy___tree_node_7f6d_ptr_b7f0f(this: *mut Self, __nd: *mut __tree_node_7f6d) {
        __tree_2d39___tree_deleter::__Cr_call___tree_node_7f6d_ptr_1308f(
            &mut __tree_2d39___tree_deleter::__Cr_new_allocator_3c13_ref_f24ca(this as *mut allocator_3c13),
            __nd,
        );
    }
}

impl __tree_6eee {
    #[inline]
    pub unsafe fn __Cr_destroy___tree_node_2ade_ptr_818d7(this: *mut Self, __nd: *mut __tree_node_2ade) {
        __tree_6eee___tree_deleter::__Cr_call___tree_node_2ade_ptr_59ca6(
            &mut __tree_6eee___tree_deleter::__Cr_new_allocator_28b7_ref_0bf1a(this as *mut allocator_28b7),
            __nd,
        );
    }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __Cr_destroy___tree_node_string_void_ptr_ptr_53109(
        this: *mut Self,
        __nd: *mut __tree_node_string_void_ptr,
    ) {
        __tree_string_f36e___tree_deleter::__Cr_call___tree_node_string_void_ptr_ptr_f2577(
            &mut __tree_string_f36e___tree_deleter::__Cr_new_allocator___tree_node_string_void_ptr_ref_955ca(
                this as *mut allocator___tree_node_string_void_ptr,
            ),
            __nd,
        );
    }
}

impl __tree_Region_ptr_aff2 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_Region_ptr_void_ptr) {
        __tree_Region_ptr_aff2___tree_deleter::call(
            &mut __tree_Region_ptr_aff2___tree_deleter::new(this as *mut allocator___tree_node_Region_ptr_void_ptr),
            __nd,
        );
    }
}

impl __tree_Region_ptr_83a4 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_Region_ptr_void_ptr) {
        __tree_Region_ptr_83a4___tree_deleter::call(
            &mut __tree_Region_ptr_83a4___tree_deleter::new(this as *mut allocator___tree_node_Region_ptr_void_ptr),
            __nd,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2d39___tree_deleter {
    pub __alloc_: *mut allocator_3c13,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_6eee___tree_deleter {
    pub __alloc_: *mut allocator_28b7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_string_f36e___tree_deleter {
    pub __alloc_: *mut allocator___tree_node_string_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_Region_ptr_aff2___tree_deleter {
    pub __alloc_: *mut allocator___tree_node_Region_ptr_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_Region_ptr_83a4___tree_deleter {
    pub __alloc_: *mut allocator___tree_node_Region_ptr_void_ptr,
}

impl __tree_2d39___tree_deleter {
    #[inline]
    pub unsafe fn __Cr_new_allocator_3c13_ref_f24ca(__alloc: *mut allocator_3c13) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_6eee___tree_deleter {
    #[inline]
    pub unsafe fn __Cr_new_allocator_28b7_ref_0bf1a(__alloc: *mut allocator_28b7) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_string_f36e___tree_deleter {
    #[inline]
    pub unsafe fn __Cr_new_allocator___tree_node_string_void_ptr_ref_955ca(
        __alloc: *mut allocator___tree_node_string_void_ptr,
    ) -> Self {
        Self { __alloc_: __alloc }
    }
}

impl __tree_Region_ptr_aff2___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator___tree_node_Region_ptr_void_ptr) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_Region_ptr_83a4___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator___tree_node_Region_ptr_void_ptr) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_2d39___tree_deleter {
    #[inline]
    pub unsafe fn __Cr_call___tree_node_7f6d_ptr_1308f(this: *mut Self, __ptr: *mut __tree_node_7f6d) {
        if __ptr.is_null() {
            return;
        }
        Self::__Cr_call___tree_node_7f6d_ptr_1308f(this, __static_fancy_pointer_cast_113c((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_eb5f::__Cr_destroy_pair_const_string_string_0_allocator_3c13_ref_pair_const_string_string_ptr_a5786(*(*this).__alloc_, __tree_node_7f6d::__Cr___get_value_b6dfa(__ptr));
        allocator_traits_eb5f::__Cr_deallocate_allocator_3c13_ref___tree_node_7f6d_ptr_usize_b3e9a(
            (*this).__alloc_,
            __ptr,
            1,
        );
        Self::__Cr_call___tree_node_7f6d_ptr_1308f(this, __static_fancy_pointer_cast_113c(right));
    }
}

impl __tree_6eee___tree_deleter {
    #[inline]
    pub unsafe fn __Cr_call___tree_node_2ade_ptr_59ca6(this: *mut Self, __ptr: *mut __tree_node_2ade) {
        if __ptr.is_null() {
            return;
        }
        Self::__Cr_call___tree_node_2ade_ptr_59ca6(this, __static_fancy_pointer_cast_c36d((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_a5a6::__Cr_destroy_pair_const_string_usize_0_allocator_28b7_ref_pair_const_string_usize_ptr__4b041(*(*this).__alloc_, __tree_node_2ade::__Cr___get_value_6bcbc(__ptr));
        allocator_traits_a5a6::__Cr_deallocate_allocator_28b7_ref___tree_node_2ade_ptr_usize_6b5d3(
            (*this).__alloc_,
            __ptr,
            1,
        );
        Self::__Cr_call___tree_node_2ade_ptr_59ca6(this, __static_fancy_pointer_cast_c36d(right));
    }
}

impl __tree_string_f36e___tree_deleter {
    #[inline]
    pub unsafe fn __Cr_call___tree_node_string_void_ptr_ptr_f2577(
        this: *mut Self,
        __ptr: *mut __tree_node_string_void_ptr,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::__Cr_call___tree_node_string_void_ptr_ptr_f2577(
            this,
            __static_fancy_pointer_cast_8c8e((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits_5304::__Cr_destroy_string_0_allocator___tree_node_string_void_ptr_ref_strin_95e2f(
            *(*this).__alloc_,
            __tree_node_string_void_ptr::__Cr___get_value_cbe4f(__ptr),
        );
        allocator_traits_5304::__Cr_deallocate_allocator___tree_node_string_void_ptr_ref___tre_5808c(
            (*this).__alloc_,
            __ptr,
            1,
        );
        Self::__Cr_call___tree_node_string_void_ptr_ptr_f2577(this, __static_fancy_pointer_cast_8c8e(right));
    }
}

impl __tree_Region_ptr_aff2___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_Region_ptr_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_dd08((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_424e::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_dd08(right));
    }
}

impl __tree_Region_ptr_83a4___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_Region_ptr_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_dd08((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_424e::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_dd08(right));
    }
}

impl __tree_ae29 {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent: *mut __map_value_compare_string_e632 = __as_transparent_string_fcb6(Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_eba7::new(transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_eba7::call(&raw const comp, __v, __tree_node_6122::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_eac4(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_0dba((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_eac4(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_0dba((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_eac4(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_string_view(this: *mut Self, __v: *const string_view) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent: *mut __map_value_compare_string_e632 = __as_transparent_string_fcb6(Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_5aa3::new(transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_5aa3::call(&raw const comp, *__v, __tree_node_6122::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_eac4(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_0dba((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_eac4(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_0dba((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_eac4(nd), node_ptr);
            }
        }
    }
}

impl __tree_Region_ptr_aff2 {
    pub unsafe fn __find_equal_Region_ptr(this: *mut Self, __v: *const *mut RegionAllocator_Region) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent: *mut RegionAllocator_AddressEndOrder =
            __as_transparent_Region_ptr_AddressEndOrder_0(Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_AddressEndOrder_8c6d::new(transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_AddressEndOrder_8c6d::call(
                &raw const comp,
                __v,
                __tree_node_Region_ptr_void_ptr::__get_value(nd),
            );
            if __lazy_compare_result_AddressEndOrder_40fc::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_b4e7(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_dd08((*nd).base.base.__left_);
            } else if __lazy_compare_result_AddressEndOrder_40fc::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_b4e7(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_dd08((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_b4e7(nd), node_ptr);
            }
        }
    }
}

impl __tree_Region_ptr_83a4 {
    pub unsafe fn __find_equal_Region_ptr(this: *mut Self, __v: *const *mut RegionAllocator_Region) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent: *mut RegionAllocator_SizeAddressOrder =
            __as_transparent_Region_ptr_SizeAddressOrder_0(Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_SizeAddressOrder_5797::new(transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_SizeAddressOrder_5797::call(
                &raw const comp,
                __v,
                __tree_node_Region_ptr_void_ptr::__get_value(nd),
            );
            if __lazy_compare_result_SizeAddressOrder_1f28::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_b4e7(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_dd08((*nd).base.base.__left_);
            } else if __lazy_compare_result_SizeAddressOrder_1f28::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_b4e7(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_dd08((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_b4e7(nd), node_ptr);
            }
        }
    }
}

impl __tree_ae29 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_Region_ptr_aff2 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_Region_ptr_83a4 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_ae29 {
    pub unsafe fn __construct_node_0d14(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_7c4f5,
        __args_3: *mut tuple,
    ) -> unique_ptr_83a8 {
        let na: *mut allocator_9f89 = Self::__node_alloc(this);
        let mut h = unique_ptr_83a8::new_0527(
            allocator_traits_8784::allocate(na, 1),
            __tree_node_destructor_659f::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_69d4(unique_ptr_83a8::op_deref_542d(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_83a8::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_Region_ptr_aff2 {
    pub unsafe fn __construct_node_Region_ptr_ref(
        this: *mut Self,
        __args: *const *mut RegionAllocator_Region,
    ) -> unique_ptr_f54b {
        let na: *mut allocator___tree_node_Region_ptr_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_f54b::new_9994(
            allocator_traits_424e::allocate(na, 1),
            __tree_node_destructor_a339::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_1891(unique_ptr_f54b::op_deref_c524(&raw const h), *na, *__args);
        (*unique_ptr_f54b::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_Region_ptr_83a4 {
    pub unsafe fn __construct_node_Region_ptr_ref(
        this: *mut Self,
        __args: *const *mut RegionAllocator_Region,
    ) -> unique_ptr_f54b {
        let na: *mut allocator___tree_node_Region_ptr_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_f54b::new_9994(
            allocator_traits_424e::allocate(na, 1),
            __tree_node_destructor_a339::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_1891(unique_ptr_f54b::op_deref_c524(&raw const h), *na, *__args);
        (*unique_ptr_f54b::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_Region_ptr_aff2 {
    pub unsafe fn __remove_node_pointer(
        this: *mut Self,
        __ptr: *mut __tree_node_Region_ptr_void_ptr,
    ) -> __tree_iterator_Region_ptr_6d94 {
        let mut r = __tree_iterator_Region_ptr_6d94::new(__ptr);
        __tree_iterator_Region_ptr_6d94::op_inc(&raw mut r);
        if (*this).__begin_node_ == &raw mut (*__ptr).base.base {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_84ed(__ptr),
        );
        r
    }
}

impl __tree_Region_ptr_83a4 {
    pub unsafe fn __remove_node_pointer(
        this: *mut Self,
        __ptr: *mut __tree_node_Region_ptr_void_ptr,
    ) -> __tree_iterator_Region_ptr_6d94 {
        let mut r = __tree_iterator_Region_ptr_6d94::new(__ptr);
        __tree_iterator_Region_ptr_6d94::op_inc(&raw mut r);
        if (*this).__begin_node_ == &raw mut (*__ptr).base.base {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_84ed(__ptr),
        );
        r
    }
}

impl __tree_Region_ptr_aff2 {
    pub unsafe fn erase(
        this: *mut Self,
        __p: __tree_const_iterator_Region_ptr_f53d,
    ) -> __tree_iterator_Region_ptr_6d94 {
        let np = __tree_const_iterator_Region_ptr_f53d::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator___tree_node_Region_ptr_void_ptr = Self::__node_alloc(this);
        allocator_traits_424e::deallocate(na, np, 1);
        r
    }
}

impl __tree_Region_ptr_83a4 {
    pub unsafe fn erase(
        this: *mut Self,
        __p: __tree_const_iterator_Region_ptr_f53d,
    ) -> __tree_iterator_Region_ptr_6d94 {
        let np = __tree_const_iterator_Region_ptr_f53d::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator___tree_node_Region_ptr_void_ptr = Self::__node_alloc(this);
        allocator_traits_424e::deallocate(na, np, 1);
        r
    }
}
