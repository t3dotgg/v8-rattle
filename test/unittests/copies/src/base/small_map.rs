// Copyright 2012 The Chromium Authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Copyright 2023 the V8 project authors. All rights reserved.
// This file is a clone of "base/containers/small_map.h" in chromium.
// Keep in sync, especially when fixing bugs.
//
// From src/base/small-map.h

use crate::lib::__functional::operations::{__Cr_equal_to_7c429, __Cr_less_755af};
use crate::lib::__hash_table::{__hash_const_iterator, __hash_iterator, __hash_node_54df};
use crate::lib::__tree::{__Cr___tree_node_51565, __tree_const_iterator_d3b5, __tree_iterator_730f};
use crate::lib::__utility::pair::{
    __Cr_make_pair_T_T_525_9be21, pair, pair_const_i32_MoveOnlyType_i32, pair_const_string_CapturedOperation,
    pair_const_string_i32, pair_const_usize_MoveOnlyType_usize,
};
use crate::lib::map::{
    __map_const_iterator, __map_iterator, map_i32_Block_ptr, map_i32_MoveOnlyType_i32, map_i32_i32,
    map_string_CapturedOperation, map_usize_MoveOnlyType_usize,
};
use crate::lib::string::basic_string;
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_95895, __hash_map_const_iterator, __hash_map_iterator, unordered_map_i32_i32,
    unordered_map_string_i32,
};
use crate::opaque::__value_type_i32_MoveOnlyType_i32;
use crate::src::base::logging::{CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::base::small_map::{
    SmallMap_1524, SmallMap_1524_ConvertToRealMap_Storage, SmallMap_16a0, SmallMap_16a0_ConvertToRealMap_Storage,
    SmallMap_16a0_const_iterator, SmallMap_16a0_iterator, SmallMap_2dbe, SmallMap_2dbe_ConvertToRealMap_Storage,
    SmallMap_38ac, SmallMap_38ac_ConvertToRealMap_Storage, SmallMap_38ac_iterator, SmallMap_3b85,
    SmallMap_3b85_ConvertToRealMap_Storage, SmallMap_3b85_iterator, SmallMap_a279_ConvertToRealMap_Storage,
    SmallMap_a279_const_iterator, SmallMap_a279_iterator, SmallMap_fb36, SmallMap_fb36_ConvertToRealMap_Storage,
    SmallMap_fb36_const_iterator, SmallMap_map_i32_Block_ptr_8_equal_key,
    SmallMap_map_i32_Block_ptr_8_equal_key_ConvertToRealMap_Storage, SmallMap_map_i32_Block_ptr_8_equal_key_iterator,
    SmallMap_map_i32_i32_4_equal_to_i32_ConvertToRealMap_Storage, SmallMap_map_i32_i32_4_equal_to_i32_iterator,
    base_SmallMap_9134b, base_SmallMap_d1e8f, kUsingFullMapSentinel, select_equal_key_equal_key,
};
use crate::src::compiler::turboshaft::graph::Block;
use crate::test_::unittests::base::smallmap_unittest::{MoveOnlyType, unordered_map_add_item_initializer};
use crate::test_::unittests::compiler::turboshaft::reducer_test::TestInstance_CapturedOperation;

impl select_equal_key_equal_key<map_string_CapturedOperation> {
    #[inline]
    pub unsafe fn call_string_ref(
        this: *mut Self,
        left: *const basic_string<i8>,
        right: *const basic_string<i8>,
    ) -> bool {
        // Implements equality in terms of a strict weak ordering comparator.
        let comp = rt::room!(__Cr_less_755af<basic_string<i8>>);
        !comp.__Cr_call_string_ref_string_ref_const_a9e2f(left, right)
            && !comp.__Cr_call_string_ref_string_ref_const_a9e2f(right, left)
    }
}

impl select_equal_key_equal_key<map_usize_MoveOnlyType_usize> {
    #[inline]
    pub unsafe fn call_usize_ref(this: *mut Self, left: usize, right: usize) -> bool {
        // Implements equality in terms of a strict weak ordering comparator.
        let comp = rt::room!(__Cr_less_755af<usize>);
        !comp.call_usize_ref(left, right) && !comp.call_usize_ref(right, left)
    }
}

impl rt::Destroy for SmallMap_38ac {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMap_38ac) { SmallMap_38ac::base_dtor_55714(this) }
}

impl rt::Destroy for SmallMap_3b85 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMap_3b85) { SmallMap_3b85::base_dtor_d58aa(this) }
}

impl rt::Destroy for base_SmallMap_d1e8f<unordered_map_i32_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallMap_d1e8f<unordered_map_i32_i32>) {
        <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_dtor_018ac(this)
    }
}

impl rt::Destroy for SmallMap_16a0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMap_16a0) { SmallMap_16a0::base_dtor_adc79(this) }
}

impl rt::Destroy for SmallMap_2dbe {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMap_2dbe) { SmallMap_2dbe::base_dtor_d3b21(this) }
}

impl rt::Destroy for SmallMap_1524 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMap_1524) { SmallMap_1524::base_dtor_d3b21(this) }
}

impl base_SmallMap_d1e8f<unordered_map_i32_i32> {
    /// Allow copy-constructor and assignment, since STL allows them too.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, src: *const Self) {
        // size_ and functor_ are initted in InitFrom()
        Self::InitFrom(this, src);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, src: *const Self) {
        if src == this as *const Self {
            return;
        }
        // This is not optimal. If src and dest are both using the small array, we
        // could skip the teardown and reconstruct. One problem to be resolved is
        // that the value_type itself is pair<const K, V>, and const K is not
        // assignable.
        Self::base_Destroy_f498f(this);
        Self::InitFrom(this, src);
    }

    #[inline]
    pub unsafe fn base_dtor_018ac(this: *mut Self) { Self::base_Destroy_f498f(this); }

    #[inline]
    pub unsafe fn find(this: *mut Self, key: *const i32) -> SmallMap_a279_iterator {
        let compare = rt::room!(__Cr_equal_to_7c429<i32>);
        if Self::UsingFullMap(this) {
            return SmallMap_a279_iterator::base_new_T_c4bef(unordered_map_i32_i32::__Cr_find_i32_ref_d55e1(
                Self::map(this),
                key,
            ));
        }
        for i in 0..(*this).size_ {
            if compare.__Cr_call_T_T_const_d51b9((*((*this).array_() as *mut pair<i32, i32>).add(i)).first, *key) {
                return SmallMap_a279_iterator::base_new_T_edb6b(((*this).array_() as *mut pair<i32, i32>).add(i));
            }
        }
        SmallMap_a279_iterator::base_new_T_edb6b(((*this).array_() as *mut pair<i32, i32>).add((*this).size_))
    }

    #[inline]
    pub unsafe fn base_find_i32_ref_const_ffb8c(this: *const Self, key: *const i32) -> SmallMap_a279_const_iterator {
        let compare = rt::room!(__Cr_equal_to_7c429<i32>);
        if Self::UsingFullMap(this) {
            return SmallMap_a279_const_iterator::base_new_T_e878b(
                unordered_map_i32_i32::__Cr_find_i32_ref_const_65ce9(Self::map_const(this), key),
            );
        }
        for i in 0..(*this).size_ {
            if compare.__Cr_call_T_T_const_d51b9((*((*this).array_() as *const pair<i32, i32>).add(i)).first, *key) {
                return SmallMap_a279_const_iterator::base_new_T_2ab5f(
                    ((*this).array_() as *const pair<i32, i32>).add(i),
                );
            }
        }
        SmallMap_a279_const_iterator::base_new_T_2ab5f(((*this).array_() as *const pair<i32, i32>).add((*this).size_))
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn base_op_index_i32_ref_7aedb(this: *mut Self, key: *const i32) -> *mut i32 {
        let compare = rt::room!(__Cr_equal_to_7c429<i32>);
        if Self::UsingFullMap(this) {
            return unordered_map_i32_i32::__Cr_op_index_i32_ref_07983(&raw mut (*this).map_, key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index = i.wrapping_sub(1);
            if compare.__Cr_call_T_T_const_d51b9((*((*this).array_() as *mut pair<i32, i32>).add(index)).first, *key) {
                return &raw mut (*((*this).array_() as *mut pair<i32, i32>).add(index)).second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 4 {
            Self::base_ConvertToRealMap_063cc(this);
            return unordered_map_i32_i32::__Cr_op_index_i32_ref_07983(&raw mut (*this).map_, key);
        }
        rt::new_at(
            ((*this).array_() as *mut pair<i32, i32>).add((*this).size_),
            pair::<i32, i32>::__Cr_new_T_T_155_a811d(*key, 0),
        );
        &raw mut (*((*this).array_() as *mut pair<i32, i32>).add({
            let v_2 = (*this).size_;
            (*this).size_ = v_2.wrapping_add(1);
            v_2
        }))
        .second
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn insert(this: *mut Self, x: *const pair<i32, i32>) -> pair<SmallMap_a279_iterator, bool> {
        let compare = rt::room!(__Cr_equal_to_7c429<i32>);
        if Self::UsingFullMap(this) {
            let ret_ = unordered_map_i32_i32::__Cr_insert_pair_const_i32_i32_ref_24cac(&raw mut (*this).map_, x);
            return __Cr_make_pair_T_T_525_9be21::<SmallMap_a279_iterator, bool>(
                SmallMap_a279_iterator::base_new_T_c4bef(ret_.first),
                ret_.second,
            );
        }
        for i in 0..(*this).size_ {
            if compare.__Cr_call_T_T_const_d51b9((*((*this).array_() as *mut pair<i32, i32>).add(i)).first, (*x).first)
            {
                return __Cr_make_pair_T_T_525_9be21::<SmallMap_a279_iterator, bool>(
                    SmallMap_a279_iterator::base_new_T_edb6b(((*this).array_() as *mut pair<i32, i32>).add(i)),
                    false,
                );
            }
        }
        if (*this).size_ == 4 {
            Self::base_ConvertToRealMap_063cc(this); // Invalidates all iterators!
            let ret_ = unordered_map_i32_i32::__Cr_insert_pair_const_i32_i32_ref_24cac(&raw mut (*this).map_, x);
            return __Cr_make_pair_T_T_525_9be21::<SmallMap_a279_iterator, bool>(
                SmallMap_a279_iterator::base_new_T_c4bef(ret_.first),
                ret_.second,
            );
        }
        rt::new_at(((*this).array_() as *mut pair<i32, i32>).add((*this).size_), *x);
        __Cr_make_pair_T_T_525_9be21::<SmallMap_a279_iterator, bool>(
            SmallMap_a279_iterator::base_new_T_edb6b(((*this).array_() as *mut pair<i32, i32>).add({
                let v_2 = (*this).size_;
                (*this).size_ = v_2.wrapping_add(1);
                v_2
            })),
            true,
        )
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn insert_1b7b(
        this: *mut Self,
        mut f: __hash_map_iterator<__hash_iterator<*mut __hash_node_54df>>,
        l: __hash_map_iterator<__hash_iterator<*mut __hash_node_54df>>,
    ) {
        while !__Cr_op_eq_T_T_95895::<i32, i32>(f, l) {
            Self::insert(this, f.op_deref());
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_54df>>::op_inc(&raw mut f);
        }
    }

    #[inline]
    pub unsafe fn base_begin_1758b(this: *mut Self) -> SmallMap_a279_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_a279_iterator::base_new_T_c4bef(unordered_map_i32_i32::begin(&raw mut (*this).map_))
        } else {
            SmallMap_a279_iterator::base_new_T_edb6b((*this).array_() as *mut pair<i32, i32>)
        }
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> SmallMap_a279_const_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_a279_const_iterator::base_new_T_e878b(unordered_map_i32_i32::begin_const(&raw const (*this).map_))
        } else {
            SmallMap_a279_const_iterator::base_new_T_2ab5f((*this).array_() as *const pair<i32, i32>)
        }
    }

    #[inline]
    pub unsafe fn base_end_94faf(this: *mut Self) -> SmallMap_a279_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_a279_iterator::base_new_T_c4bef(unordered_map_i32_i32::end(&raw mut (*this).map_))
        } else {
            SmallMap_a279_iterator::base_new_T_edb6b(((*this).array_() as *mut pair<i32, i32>).add((*this).size_))
        }
    }

    #[inline]
    pub unsafe fn base_end_const_5658f(this: *const Self) -> SmallMap_a279_const_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_a279_const_iterator::base_new_T_e878b(unordered_map_i32_i32::end_const(&raw const (*this).map_))
        } else {
            SmallMap_a279_const_iterator::base_new_T_2ab5f(
                ((*this).array_() as *const pair<i32, i32>).add((*this).size_),
            )
        }
    }

    #[inline]
    pub unsafe fn base_size_const_0cf3e(this: *const Self) -> usize {
        if Self::UsingFullMap(this) { unordered_map_i32_i32::size(&raw const (*this).map_) } else { (*this).size_ }
    }

    #[inline]
    pub unsafe fn base_empty_const_7c05a(this: *const Self) -> bool {
        if Self::UsingFullMap(this) {
            unordered_map_i32_i32::empty(&raw const (*this).map_)
        } else {
            (*this).size_ == 0
        }
    }

    #[inline(always)]
    pub unsafe fn map(this: *mut Self) -> *mut unordered_map_i32_i32 {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        &raw mut (*this).map_
    }

    #[inline(never)]
    pub unsafe fn base_ConvertToRealMap_063cc(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMap_a279_ConvertToRealMap_Storage::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(
                (&raw mut temp.array as *mut pair<i32, i32>).add(i),
                *((*this).array_() as *mut pair<i32, i32>).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = kUsingFullMapSentinel;
        (*this).functor_.internal_call_T_const_9e0e5(&raw mut (*this).map_);
        // Insert elements into it.
        for i in 0..4usize {
            unordered_map_i32_i32::__Cr_insert_pair_const_i32_i32_ref_427ca(
                &raw mut (*this).map_,
                (&raw mut temp.array as *mut pair<i32, i32>).add(i),
            );
        }
    }

    /// Helpers for constructors and destructors.
    #[inline]
    pub unsafe fn InitFrom(this: *mut Self, src: *const Self) {
        (*this).size_ = (*src).size_;
        if Self::UsingFullMap(src) {
            (*this).functor_.internal_call_T_const_9e0e5(&raw mut (*this).map_);
            unordered_map_i32_i32::op_assign_unordered_map_i32_i32_ref(&raw mut (*this).map_, &raw const (*src).map_);
        } else {
            let mut i: usize = 0;
            while i < (*this).size_ {
                rt::new_at(
                    ((*this).array_() as *mut pair<i32, i32>).add(i),
                    *((*src).array_() as *const pair<i32, i32>).add(i),
                );
                i = i.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn base_Destroy_f498f(this: *mut Self) {
        if Self::UsingFullMap(this) {
            unordered_map_i32_i32::__Cr_dtor_0fbf7(&raw mut (*this).map_);
        }
    }
}

impl SmallMap_38ac {
    #[inline]
    pub unsafe fn base_dtor_55714(this: *mut Self) { Self::base_Destroy_25ec2(this); }

    #[inline]
    pub unsafe fn base_op_index_i32_ref_238da(this: *mut Self, key: *const i32) -> *mut MoveOnlyType<i32> {
        let mut compare = rt::room!(select_equal_key_equal_key<map_i32_MoveOnlyType_i32>);
        if Self::UsingFullMap(this) {
            return map_i32_MoveOnlyType_i32::__Cr_op_index_i32_ref_743cf(&raw mut (*this).map_, key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index = i.wrapping_sub(1);
            if select_equal_key_equal_key::<map_i32_MoveOnlyType_i32>::call_i32_ref(
                &raw mut compare,
                (*((*this).array_() as *mut pair_const_i32_MoveOnlyType_i32).add(index)).first,
                *key,
            ) {
                return &raw mut (*((*this).array_() as *mut pair_const_i32_MoveOnlyType_i32).add(index)).second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 2 {
            Self::base_ConvertToRealMap_4715f(this);
            return map_i32_MoveOnlyType_i32::__Cr_op_index_i32_ref_743cf(&raw mut (*this).map_, key);
        }
        pair_const_i32_MoveOnlyType_i32::ctor_i32_ref_MoveOnlyType_i32_0(
            ((*this).array_() as *mut pair_const_i32_MoveOnlyType_i32).add((*this).size_),
            *key,
            &mut MoveOnlyType::<i32>::new(),
        );
        &raw mut (*((*this).array_() as *mut pair_const_i32_MoveOnlyType_i32).add({
            let v_2 = (*this).size_;
            (*this).size_ = v_2.wrapping_add(1);
            v_2
        }))
        .second
    }

    #[inline]
    pub unsafe fn base_begin_e0c00(this: *mut Self) -> SmallMap_38ac_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_38ac_iterator::base_new_T_c4bef(map_i32_MoveOnlyType_i32::begin::<
                __Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32>,
            >(&raw mut (*this).map_))
        } else {
            SmallMap_38ac_iterator::base_new_T_19fff((*this).array_() as *mut pair_const_i32_MoveOnlyType_i32)
        }
    }

    #[inline]
    pub unsafe fn base_end_4f782(this: *mut Self) -> SmallMap_38ac_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_38ac_iterator::base_new_T_c4bef(map_i32_MoveOnlyType_i32::end::<
                __Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32>,
            >(&raw mut (*this).map_))
        } else {
            SmallMap_38ac_iterator::base_new_T_19fff(
                ((*this).array_() as *mut pair_const_i32_MoveOnlyType_i32).add((*this).size_),
            )
        }
    }

    /// Invalidates iterators. Returns iterator following the last removed element.
    #[inline]
    pub unsafe fn erase(this: *mut Self, position: *const SmallMap_38ac_iterator) -> SmallMap_38ac_iterator {
        if Self::UsingFullMap(this) {
            return SmallMap_38ac_iterator::base_new_T_c4bef(map_i32_MoveOnlyType_i32::__Cr_erase_T_e90f1::<
                __Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32>,
            >(
                &raw mut (*this).map_, (*position).map_iter_
            ));
        }
        let i =
            rt::ptr_diff((*position).array_iter_, (*this).array_() as *const pair_const_i32_MoveOnlyType_i32) as usize;
        // TODO(crbug.com/817982): When we have a checked iterator, this CHECK might
        // not be necessary.
        let _cmp = CmpLEImpl_usize_usize(i, (*this).size_);
        rt::check!(_cmp, V8_Fatal, c"i <= size_");
        (*this).size_ = (*this).size_.wrapping_sub(1);
        if i != (*this).size_ {
            pair_const_i32_MoveOnlyType_i32::ctor_pair_const_i32_MoveOnlyType_i32_ref(
                ((*this).array_() as *mut pair_const_i32_MoveOnlyType_i32).add(i),
                ((*this).array_() as *mut pair_const_i32_MoveOnlyType_i32).add((*this).size_),
            );
            return SmallMap_38ac_iterator::base_new_T_19fff(
                ((*this).array_() as *mut pair_const_i32_MoveOnlyType_i32).add(i),
            );
        }
        Self::base_end_4f782(this)
    }

    #[inline]
    pub unsafe fn base_size_const_54205(this: *const Self) -> usize {
        if Self::UsingFullMap(this) { map_i32_MoveOnlyType_i32::size(&raw const (*this).map_) } else { (*this).size_ }
    }

    #[inline(never)]
    pub unsafe fn base_ConvertToRealMap_4715f(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMap_38ac_ConvertToRealMap_Storage::new();
        // Move the current elements into a temporary array.
        for i in 0..2usize {
            pair_const_i32_MoveOnlyType_i32::ctor_pair_const_i32_MoveOnlyType_i32_ref(
                (&raw mut temp.array as *mut pair_const_i32_MoveOnlyType_i32).add(i),
                ((*this).array_() as *mut pair_const_i32_MoveOnlyType_i32).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = kUsingFullMapSentinel;
        (*this).functor_.internal_call_T_const_5460b(&raw mut (*this).map_);
        // Insert elements into it.
        for i in 0..2usize {
            map_i32_MoveOnlyType_i32::insert_pair_const_i32_MoveOnlyType_i32_ref(
                &raw mut (*this).map_,
                (&raw mut temp.array as *mut pair_const_i32_MoveOnlyType_i32).add(i),
            );
        }
    }

    #[inline]
    pub unsafe fn base_Destroy_25ec2(this: *mut Self) {
        if Self::UsingFullMap(this) {
            map_i32_MoveOnlyType_i32::__Cr_dtor_d26fd(&raw mut (*this).map_);
        }
    }
}

impl SmallMap_map_i32_Block_ptr_8_equal_key {
    #[inline]
    pub unsafe fn base_dtor_35112(this: *mut Self) { Self::base_Destroy_07ff2(this); }

    #[inline]
    pub unsafe fn find(this: *mut Self, key: *const i32) -> SmallMap_map_i32_Block_ptr_8_equal_key_iterator {
        let mut compare = rt::room!(select_equal_key_equal_key<map_i32_Block_ptr>);
        if Self::UsingFullMap(this) {
            return SmallMap_map_i32_Block_ptr_8_equal_key_iterator::base_new_T_c4bef(
                map_i32_Block_ptr::__Cr_find_i32_ref_4a357(Self::map(this), key),
            );
        }
        for i in 0..(*this).size_ {
            if select_equal_key_equal_key::<map_i32_Block_ptr>::call_i32_ref(
                &raw mut compare,
                (*((*this).array_() as *mut pair<i32, *mut Block>).add(i)).first,
                *key,
            ) {
                return SmallMap_map_i32_Block_ptr_8_equal_key_iterator::base_new_T_19fff(
                    ((*this).array_() as *mut pair<i32, *mut Block>).add(i),
                );
            }
        }
        SmallMap_map_i32_Block_ptr_8_equal_key_iterator::base_new_T_19fff(
            ((*this).array_() as *mut pair<i32, *mut Block>).add((*this).size_),
        )
    }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, key: *const i32) -> *mut *mut Block {
        let mut compare = rt::room!(select_equal_key_equal_key<map_i32_Block_ptr>);
        if Self::UsingFullMap(this) {
            return map_i32_Block_ptr::__Cr_op_index_i32_ref_77987((*this).map_(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index = i.wrapping_sub(1);
            if select_equal_key_equal_key::<map_i32_Block_ptr>::call_i32_ref(
                &raw mut compare,
                (*((*this).array_() as *mut pair<i32, *mut Block>).add(index)).first,
                *key,
            ) {
                return &raw mut (*((*this).array_() as *mut pair<i32, *mut Block>).add(index)).second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 8 {
            Self::base_ConvertToRealMap_62d76(this);
            return map_i32_Block_ptr::__Cr_op_index_i32_ref_77987((*this).map_(), key);
        }
        rt::new_at(
            ((*this).array_() as *mut pair<i32, *mut Block>).add((*this).size_),
            pair::<i32, *mut Block>::__Cr_new_T_T_155_a811d(*key, std::ptr::null_mut::<Block>()),
        );
        &raw mut (*((*this).array_() as *mut pair<i32, *mut Block>).add({
            let v_2 = (*this).size_;
            (*this).size_ = v_2.wrapping_add(1);
            v_2
        }))
        .second
    }

    #[inline(never)]
    pub unsafe fn base_ConvertToRealMap_62d76(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMap_map_i32_Block_ptr_8_equal_key_ConvertToRealMap_Storage::new();
        // Move the current elements into a temporary array.
        for i in 0..8usize {
            rt::new_at(
                (&raw mut temp.array as *mut pair<i32, *mut Block>).add(i),
                *((*this).array_() as *mut pair<i32, *mut Block>).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = kUsingFullMapSentinel;
        (*this).functor_.internal_call_T_const_5460b((*this).map_());
        // Insert elements into it.
        for i in 0..8usize {
            map_i32_Block_ptr::__Cr_insert_T_c123b(
                (*this).map_(),
                (&raw mut temp.array as *mut pair<i32, *mut Block>).add(i),
            );
        }
    }

    #[inline]
    pub unsafe fn base_Destroy_07ff2(this: *mut Self) {
        if Self::UsingFullMap(this) {
            map_i32_Block_ptr::__Cr_dtor_d75ed((*this).map_());
        }
    }
}

impl SmallMap_fb36 {
    #[inline]
    pub unsafe fn base_dtor_bb526(this: *mut Self) { Self::base_Destroy_7f51b(this); }

    #[inline]
    pub unsafe fn find_string_ref_const(
        this: *const Self,
        key: *const basic_string<i8>,
    ) -> SmallMap_fb36_const_iterator {
        let mut compare = rt::room!(select_equal_key_equal_key<map_string_CapturedOperation>);
        if Self::UsingFullMap(this) {
            return SmallMap_fb36_const_iterator::base_new_T_e878b(
                map_string_CapturedOperation::__Cr_find_string_ref_const_053df(Self::map_const(this), key),
            );
        }
        for i in 0..(*this).size_ {
            if select_equal_key_equal_key::<map_string_CapturedOperation>::call_string_ref(
                &raw mut compare,
                &raw const (*(&raw const (*this).array_ as *const pair_const_string_CapturedOperation).add(i)).first,
                key,
            ) {
                return SmallMap_fb36_const_iterator::base_new_T_007fd(
                    (&raw const (*this).array_ as *const pair_const_string_CapturedOperation).add(i),
                );
            }
        }
        SmallMap_fb36_const_iterator::base_new_T_007fd(
            (&raw const (*this).array_ as *const pair_const_string_CapturedOperation).add((*this).size_),
        )
    }

    #[inline]
    pub unsafe fn base_op_index_string_ref_9cf2a(
        this: *mut Self,
        key: *const basic_string<i8>,
    ) -> *mut TestInstance_CapturedOperation {
        let mut compare = rt::room!(select_equal_key_equal_key<map_string_CapturedOperation>);
        if Self::UsingFullMap(this) {
            return map_string_CapturedOperation::__Cr_op_index_string_ref_35ed6((*this).map_(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index = i.wrapping_sub(1);
            if select_equal_key_equal_key::<map_string_CapturedOperation>::call_string_ref(
                &raw mut compare,
                &raw const (*(&raw mut (*this).array_ as *mut pair_const_string_CapturedOperation).add(index)).first,
                key,
            ) {
                return &raw mut (*(&raw mut (*this).array_ as *mut pair_const_string_CapturedOperation).add(index))
                    .second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 4 {
            Self::base_ConvertToRealMap_768bc(this);
            return map_string_CapturedOperation::__Cr_op_index_string_ref_35ed6((*this).map_(), key);
        }
        {
            rt::temp!(t_2, TestInstance_CapturedOperation);
            let p_1 = (&raw mut (*this).array_ as *mut pair_const_string_CapturedOperation).add((*this).size_);
            *t_2.p() = rt::zeroed!(TestInstance_CapturedOperation);
            TestInstance_CapturedOperation::ctor(t_2.p());
            pair_const_string_CapturedOperation::ctor_string_ref_CapturedOperation_0(p_1, key, t_2.live());
        }
        let v_3 = (*this).size_;
        (*this).size_ = v_3.wrapping_add(1);
        &raw mut (*(&raw mut (*this).array_ as *mut pair_const_string_CapturedOperation).add(v_3)).second
    }

    #[inline(always)]
    pub unsafe fn map_const(this: *const Self) -> *const map_string_CapturedOperation {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        (*this).map_()
    }

    #[inline(never)]
    pub unsafe fn base_ConvertToRealMap_768bc(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        rt::local!(temp, SmallMap_fb36_ConvertToRealMap_Storage);
        SmallMap_fb36_ConvertToRealMap_Storage::ctor(temp);
        let _temp = rt::guard(temp);
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            pair_const_string_CapturedOperation::ctor_pair_const_string_CapturedOperation_ref(
                (&raw mut (*temp).array as *mut pair_const_string_CapturedOperation).add(i),
                (&raw mut (*this).array_ as *mut pair_const_string_CapturedOperation).add(i),
            );
            pair_const_string_CapturedOperation::__Cr_dtor_7b4a2(
                (&raw mut (*this).array_ as *mut pair_const_string_CapturedOperation).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = kUsingFullMapSentinel;
        (*this).functor_.internal_call_T_const_5460b((*this).map_());
        // Insert elements into it.
        for i in 0..4usize {
            map_string_CapturedOperation::insert_pair_const_string_CapturedOperation_ref(
                (*this).map_(),
                (&raw mut (*temp).array as *mut pair_const_string_CapturedOperation).add(i),
            );
            pair_const_string_CapturedOperation::__Cr_dtor_7b4a2(
                (&raw mut (*temp).array as *mut pair_const_string_CapturedOperation).add(i),
            );
        }
    }

    #[inline]
    pub unsafe fn base_Destroy_7f51b(this: *mut Self) {
        if Self::UsingFullMap(this) {
            map_string_CapturedOperation::__Cr_dtor_17fd1((*this).map_());
        } else {
            let mut i: usize = 0;
            while i < (*this).size_ {
                pair_const_string_CapturedOperation::__Cr_dtor_7b4a2(
                    (&raw mut (*this).array_ as *mut pair_const_string_CapturedOperation).add(i),
                );
                i = i.wrapping_add(1);
            }
        }
    }
}

impl SmallMap_3b85 {
    #[inline]
    pub unsafe fn base_dtor_d58aa(this: *mut Self) { Self::base_Destroy_a5b91(this); }

    #[inline]
    pub unsafe fn find_usize_ref(this: *mut Self, key: *const usize) -> SmallMap_3b85_iterator {
        let mut compare = rt::room!(select_equal_key_equal_key<map_usize_MoveOnlyType_usize>);
        if Self::UsingFullMap(this) {
            return SmallMap_3b85_iterator::base_new_T_c4bef(map_usize_MoveOnlyType_usize::__Cr_find_usize_ref_f3cc7(
                Self::map(this),
                key,
            ));
        }
        for i in 0..(*this).size_ {
            if select_equal_key_equal_key::<map_usize_MoveOnlyType_usize>::call_usize_ref(
                &raw mut compare,
                (*(&raw mut (*this).array_ as *mut pair_const_usize_MoveOnlyType_usize).add(i)).first,
                *key,
            ) {
                return SmallMap_3b85_iterator::base_new_T_19fff(
                    (&raw mut (*this).array_ as *mut pair_const_usize_MoveOnlyType_usize).add(i),
                );
            }
        }
        SmallMap_3b85_iterator::base_new_T_19fff(
            (&raw mut (*this).array_ as *mut pair_const_usize_MoveOnlyType_usize).add((*this).size_),
        )
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn emplace_usize_ref_MoveOnlyType_usize(
        this: *mut Self,
        args: *mut usize,
        args_2: *mut MoveOnlyType<usize>,
    ) -> pair<SmallMap_3b85_iterator, bool> {
        let mut compare = rt::room!(select_equal_key_equal_key<map_usize_MoveOnlyType_usize>);
        if Self::UsingFullMap(this) {
            let ret_ = map_usize_MoveOnlyType_usize::emplace_usize_ref_MoveOnlyType_usize((*this).map_(), args, args_2);
            return __Cr_make_pair_T_T_525_9be21::<SmallMap_3b85_iterator, bool>(
                SmallMap_3b85_iterator::base_new_T_c4bef(ret_.first),
                ret_.second,
            );
        }
        rt::local!(x, pair_const_usize_MoveOnlyType_usize);
        pair_const_usize_MoveOnlyType_usize::ctor_usize_ref_MoveOnlyType_usize_0(x, *args, args_2);
        for i in 0..(*this).size_ {
            if select_equal_key_equal_key::<map_usize_MoveOnlyType_usize>::call_usize_ref(
                &raw mut compare,
                (*(&raw mut (*this).array_ as *mut pair_const_usize_MoveOnlyType_usize).add(i)).first,
                (*x).first,
            ) {
                return __Cr_make_pair_T_T_525_9be21::<SmallMap_3b85_iterator, bool>(
                    SmallMap_3b85_iterator::base_new_T_19fff(
                        (&raw mut (*this).array_ as *mut pair_const_usize_MoveOnlyType_usize).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size_ == 4 {
            Self::base_ConvertToRealMap_8f796(this); // Invalidates all iterators!
            let ret_ = map_usize_MoveOnlyType_usize::emplace_fb9c((*this).map_(), x);
            return __Cr_make_pair_T_T_525_9be21::<SmallMap_3b85_iterator, bool>(
                SmallMap_3b85_iterator::base_new_T_c4bef(ret_.first),
                ret_.second,
            );
        }
        pair_const_usize_MoveOnlyType_usize::ctor_pair_const_usize_MoveOnlyType_usize_ref(
            (&raw mut (*this).array_ as *mut pair_const_usize_MoveOnlyType_usize).add((*this).size_),
            x,
        );
        let v_2 = (*this).size_;
        (*this).size_ = v_2.wrapping_add(1);
        __Cr_make_pair_T_T_525_9be21::<SmallMap_3b85_iterator, bool>(
            SmallMap_3b85_iterator::base_new_T_19fff(
                (&raw mut (*this).array_ as *mut pair_const_usize_MoveOnlyType_usize).add(v_2),
            ),
            true,
        )
    }

    #[inline]
    pub unsafe fn base_empty_const_bc8bf(this: *const Self) -> bool {
        if Self::UsingFullMap(this) { map_usize_MoveOnlyType_usize::empty((*this).map_()) } else { (*this).size_ == 0 }
    }

    #[inline(never)]
    pub unsafe fn base_ConvertToRealMap_8f796(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMap_3b85_ConvertToRealMap_Storage::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            pair_const_usize_MoveOnlyType_usize::ctor_pair_const_usize_MoveOnlyType_usize_ref(
                (&raw mut temp.array as *mut pair_const_usize_MoveOnlyType_usize).add(i),
                (&raw mut (*this).array_ as *mut pair_const_usize_MoveOnlyType_usize).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = kUsingFullMapSentinel;
        (*this).functor_.internal_call_T_const_5460b((*this).map_());
        // Insert elements into it.
        for i in 0..4usize {
            map_usize_MoveOnlyType_usize::insert_pair_const_usize_MoveOnlyType_usize_ref(
                (*this).map_(),
                (&raw mut temp.array as *mut pair_const_usize_MoveOnlyType_usize).add(i),
            );
        }
    }

    #[inline]
    pub unsafe fn base_Destroy_a5b91(this: *mut Self) {
        if Self::UsingFullMap(this) {
            map_usize_MoveOnlyType_usize::__Cr_dtor_d75ed((*this).map_());
        }
    }
}

impl SmallMap_16a0 {
    #[inline]
    pub unsafe fn base_dtor_adc79(this: *mut Self) { Self::base_Destroy_7cf47(this); }

    #[inline]
    pub unsafe fn find_string_ref(this: *mut Self, key: *const basic_string<i8>) -> SmallMap_16a0_iterator {
        let compare = rt::room!(__Cr_equal_to_7c429<basic_string<i8>>);
        if Self::UsingFullMap(this) {
            return SmallMap_16a0_iterator::base_new_T_c4bef(unordered_map_string_i32::__Cr_find_string_ref_58c91(
                Self::map(this),
                key,
            ));
        }
        for i in 0..(*this).size_ {
            if compare.call_string_ref(&raw const (*((*this).array_() as *mut pair_const_string_i32).add(i)).first, key)
            {
                return SmallMap_16a0_iterator::base_new_T_edb6b(
                    ((*this).array_() as *mut pair_const_string_i32).add(i),
                );
            }
        }
        SmallMap_16a0_iterator::base_new_T_edb6b(((*this).array_() as *mut pair_const_string_i32).add((*this).size_))
    }

    #[inline]
    pub unsafe fn find_string_ref_const(
        this: *const Self,
        key: *const basic_string<i8>,
    ) -> SmallMap_16a0_const_iterator {
        let compare = rt::room!(__Cr_equal_to_7c429<basic_string<i8>>);
        if Self::UsingFullMap(this) {
            return SmallMap_16a0_const_iterator::base_new_T_e878b(
                unordered_map_string_i32::__Cr_find_string_ref_const_50d79(Self::map_const(this), key),
            );
        }
        for i in 0..(*this).size_ {
            if compare
                .call_string_ref(&raw const (*((*this).array_() as *const pair_const_string_i32).add(i)).first, key)
            {
                return SmallMap_16a0_const_iterator::base_new_T_2ab5f(
                    ((*this).array_() as *const pair_const_string_i32).add(i),
                );
            }
        }
        SmallMap_16a0_const_iterator::base_new_T_2ab5f(
            ((*this).array_() as *const pair_const_string_i32).add((*this).size_),
        )
    }

    #[inline]
    pub unsafe fn op_index_string_ref(this: *mut Self, key: *const basic_string<i8>) -> *mut i32 {
        let compare = rt::room!(__Cr_equal_to_7c429<basic_string<i8>>);
        if Self::UsingFullMap(this) {
            return unordered_map_string_i32::__Cr_op_index_string_ref_38967((*this).map_(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index = i.wrapping_sub(1);
            if compare
                .call_string_ref(&raw const (*((*this).array_() as *mut pair_const_string_i32).add(index)).first, key)
            {
                return &raw mut (*((*this).array_() as *mut pair_const_string_i32).add(index)).second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 4 {
            Self::base_ConvertToRealMap_93894(this);
            return unordered_map_string_i32::__Cr_op_index_string_ref_38967((*this).map_(), key);
        }
        pair_const_string_i32::__Cr_ctor_string_ref_T_155_d60c1(
            ((*this).array_() as *mut pair_const_string_i32).add((*this).size_),
            key,
            &mut 0,
        );
        &raw mut (*((*this).array_() as *mut pair_const_string_i32).add({
            let v_2 = (*this).size_;
            (*this).size_ = v_2.wrapping_add(1);
            v_2
        }))
        .second
    }

    #[inline]
    pub unsafe fn base_begin_ab192(this: *mut Self) -> SmallMap_16a0_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_16a0_iterator::base_new_T_c4bef(unordered_map_string_i32::begin((*this).map_()))
        } else {
            SmallMap_16a0_iterator::base_new_T_edb6b((*this).array_() as *mut pair_const_string_i32)
        }
    }

    #[inline]
    pub unsafe fn base_end_44b93(this: *mut Self) -> SmallMap_16a0_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_16a0_iterator::base_new_T_c4bef(unordered_map_string_i32::end((*this).map_()))
        } else {
            SmallMap_16a0_iterator::base_new_T_edb6b(
                ((*this).array_() as *mut pair_const_string_i32).add((*this).size_),
            )
        }
    }

    #[inline]
    pub unsafe fn base_end_const_e6202(this: *const Self) -> SmallMap_16a0_const_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_16a0_const_iterator::base_new_T_e878b(unordered_map_string_i32::end_const((*this).map_()))
        } else {
            SmallMap_16a0_const_iterator::base_new_T_2ab5f(
                ((*this).array_() as *const pair_const_string_i32).add((*this).size_),
            )
        }
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        if Self::UsingFullMap(this) {
            unordered_map_string_i32::__Cr_dtor_6a15f((*this).map_());
        } else {
            let mut i: usize = 0;
            while i < (*this).size_ {
                pair_const_string_i32::__Cr_dtor_aa801(((*this).array_() as *mut pair_const_string_i32).add(i));
                i = i.wrapping_add(1);
            }
        }
        (*this).size_ = 0;
    }

    #[inline]
    pub unsafe fn base_erase_iterator_ref_54c7c(
        this: *mut Self,
        position: *const SmallMap_16a0_iterator,
    ) -> SmallMap_16a0_iterator {
        if Self::UsingFullMap(this) {
            return SmallMap_16a0_iterator::base_new_T_c4bef(unordered_map_string_i32::__Cr_erase_T_d10a5(
                (*this).map_(),
                (*position).map_iter_,
            ));
        }
        let i = rt::ptr_diff((*position).array_iter_, (*this).array_() as *const pair_const_string_i32) as usize;
        // TODO(crbug.com/817982): When we have a checked iterator, this CHECK might
        // not be necessary.
        let _cmp = CmpLEImpl_usize_usize(i, (*this).size_);
        rt::check!(_cmp, V8_Fatal, c"i <= size_");
        pair_const_string_i32::__Cr_dtor_aa801(((*this).array_() as *mut pair_const_string_i32).add(i));
        (*this).size_ = (*this).size_.wrapping_sub(1);
        if i != (*this).size_ {
            pair_const_string_i32::__Cr_ctor_T_4c4c3(
                ((*this).array_() as *mut pair_const_string_i32).add(i),
                ((*this).array_() as *mut pair_const_string_i32).add((*this).size_),
            );
            pair_const_string_i32::__Cr_dtor_aa801(((*this).array_() as *mut pair_const_string_i32).add((*this).size_));
            return SmallMap_16a0_iterator::base_new_T_edb6b(((*this).array_() as *mut pair_const_string_i32).add(i));
        }
        Self::base_end_44b93(this)
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, key: *const basic_string<i8>) -> usize {
        let iter = Self::find_string_ref(this, key);
        if SmallMap_16a0_iterator::base_op_eq_iterator_ref_const_0f9bf(&raw const iter, Self::base_end_44b93(this)) {
            return 0;
        }
        Self::base_erase_iterator_ref_54c7c(this, &raw const iter);
        1
    }

    #[inline]
    pub unsafe fn count(this: *const Self, key: *const basic_string<i8>) -> usize {
        (if SmallMap_16a0_const_iterator::base_op_eq_const_iterator_ref_const_e43b9(
            &Self::find_string_ref_const(this, key),
            &Self::base_end_const_e6202(this),
        ) {
            0i32
        } else {
            1i32
        }) as usize
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::UsingFullMap(this) { unordered_map_string_i32::size((*this).map_()) } else { (*this).size_ }
    }

    #[inline]
    pub unsafe fn base_empty_const_6cedf(this: *const Self) -> bool {
        if Self::UsingFullMap(this) { unordered_map_string_i32::empty((*this).map_()) } else { (*this).size_ == 0 }
    }

    #[inline(always)]
    pub unsafe fn map_const(this: *const Self) -> *const unordered_map_string_i32 {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        (*this).map_()
    }

    #[inline(never)]
    pub unsafe fn base_ConvertToRealMap_93894(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMap_16a0_ConvertToRealMap_Storage::new();
        let _temp = rt::guard(&raw mut temp);
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            pair_const_string_i32::__Cr_ctor_T_4c4c3(
                (&raw mut temp.array as *mut pair_const_string_i32).add(i),
                ((*this).array_() as *mut pair_const_string_i32).add(i),
            );
            pair_const_string_i32::__Cr_dtor_aa801(((*this).array_() as *mut pair_const_string_i32).add(i));
        }
        // Initialize the map.
        (*this).size_ = kUsingFullMapSentinel;
        (*this).functor_.internal_call_T_const_9e0e5((*this).map_());
        // Insert elements into it.
        for i in 0..4usize {
            unordered_map_string_i32::insert_pair_const_string_i32_ref(
                (*this).map_(),
                (&raw mut temp.array as *mut pair_const_string_i32).add(i),
            );
            pair_const_string_i32::__Cr_dtor_aa801((&raw mut temp.array as *mut pair_const_string_i32).add(i));
        }
    }

    #[inline]
    pub unsafe fn base_Destroy_7cf47(this: *mut Self) {
        if Self::UsingFullMap(this) {
            unordered_map_string_i32::__Cr_dtor_6a15f((*this).map_());
        } else {
            let mut i: usize = 0;
            while i < (*this).size_ {
                pair_const_string_i32::__Cr_dtor_aa801(((*this).array_() as *mut pair_const_string_i32).add(i));
                i = i.wrapping_add(1);
            }
        }
    }
}

impl SmallMap_a279_iterator {
    #[inline(always)]
    pub unsafe fn new() -> Self {
        Self {
            array_iter_: std::ptr::null_mut::<pair<i32, i32>>(),
            map_iter_: __hash_map_iterator::<__hash_iterator<*mut __hash_node_54df>>::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let result = *this;
        Self::base_op_inc_05b81(this);
        result
    }

    #[inline(always)]
    pub unsafe fn base_op_deref_const_4a4ff(self) -> *mut pair<i32, i32> {
        if !self.array_iter_.is_null() { self.array_iter_ } else { self.map_iter_.op_deref() }
    }
}

impl SmallMap_map_i32_i32_4_equal_to_i32_iterator {
    #[inline(always)]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ = (*this).array_iter_.sub(1);
        } else {
            __map_iterator::<__tree_iterator_730f>::__Cr_op_dec_14cbf(&raw mut (*this).map_iter_);
        }
        this
    }

    #[inline(always)]
    pub unsafe fn base_op_arrow_const_fc3ee(this: *const Self) -> *mut pair<i32, i32> {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_a279_const_iterator {
    /// Non-explicit constructor lets us convert regular iterators to const
    /// iterators.
    #[inline(always)]
    pub unsafe fn new_iterator_ref(other: SmallMap_a279_iterator) -> Self {
        Self {
            array_iter_: other.array_iter_,
            map_iter_: __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_54df>>::__Cr_new_T_f60d3(
                other.map_iter_,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn base_op_inc_ddfcd(this: *mut Self) -> *mut Self {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ = (*this).array_iter_.add(1);
        } else {
            __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_54df>>::op_inc(
                &raw mut (*this).map_iter_,
            );
        }
        this
    }

    #[inline(always)]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let result = *this;
        Self::base_op_inc_ddfcd(this);
        result
    }

    #[inline(always)]
    pub unsafe fn base_op_arrow_const_e88df(self) -> *const pair<i32, i32> {
        if !self.array_iter_.is_null() { self.array_iter_ } else { self.map_iter_.op_arrow() }
    }
}

impl SmallMap_fb36_const_iterator {
    #[inline(always)]
    pub unsafe fn base_op_arrow_const_f0ce9(this: *const Self) -> *const pair_const_string_CapturedOperation {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_const_iterator::<__tree_const_iterator_d3b5>::__Cr_op_arrow_const_d574b(&raw const (*this).map_iter_)
        }
    }
}

impl base_SmallMap_9134b<__Cr_equal_to_7c429<i32>> {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, key: *const i32) -> *mut i32 {
        let compare = rt::room!(__Cr_equal_to_7c429<i32>);
        if Self::UsingFullMap(this) {
            return map_i32_i32::__Cr_op_index_i32_ref_5e3bc((*this).map_(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index = i.wrapping_sub(1);
            if compare
                .__Cr_call_T_T_const_d51b9((*(&raw mut (*this).array_ as *mut pair<i32, i32>).add(index)).first, *key)
            {
                return &raw mut (*(&raw mut (*this).array_ as *mut pair<i32, i32>).add(index)).second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 4 {
            Self::base_ConvertToRealMap_47ddc(this);
            return map_i32_i32::__Cr_op_index_i32_ref_5e3bc((*this).map_(), key);
        }
        rt::new_at(
            (&raw mut (*this).array_ as *mut pair<i32, i32>).add((*this).size_),
            pair::<i32, i32>::__Cr_new_T_T_155_a811d(*key, 0),
        );
        let v_2 = (*this).size_;
        (*this).size_ = v_2.wrapping_add(1);
        &raw mut (*(&raw mut (*this).array_ as *mut pair<i32, i32>).add(v_2)).second
    }

    #[inline(never)]
    pub unsafe fn base_ConvertToRealMap_47ddc(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMap_map_i32_i32_4_equal_to_i32_ConvertToRealMap_Storage::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(
                (&raw mut temp.array as *mut pair<i32, i32>).add(i),
                *(&raw mut (*this).array_ as *mut pair<i32, i32>).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = kUsingFullMapSentinel;
        (*this).functor_.internal_call_T_const_5460b((*this).map_());
        // Insert elements into it.
        for i in 0..4usize {
            map_i32_i32::insert_pair_const_i32_i32_ref(
                (*this).map_(),
                (&raw mut temp.array as *mut pair<i32, i32>).add(i),
            );
        }
    }
}

impl SmallMap_2dbe {
    #[inline]
    pub unsafe fn base_op_index_i32_ref_f0f9f(this: *mut Self, key: *const i32) -> *mut i32 {
        let compare = rt::room!(__Cr_equal_to_7c429<i32>);
        if Self::UsingFullMap(this) {
            return unordered_map_i32_i32::__Cr_op_index_i32_ref_07983(
                &raw mut (*this).map_ as *mut unordered_map_i32_i32,
                key,
            );
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index = i.wrapping_sub(1);
            if compare.__Cr_call_T_T_const_d51b9((*((*this).array_() as *mut pair<i32, i32>).add(index)).first, *key) {
                return &raw mut (*((*this).array_() as *mut pair<i32, i32>).add(index)).second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 4 {
            Self::base_ConvertToRealMap_6dfeb(this);
            return unordered_map_i32_i32::__Cr_op_index_i32_ref_07983(
                &raw mut (*this).map_ as *mut unordered_map_i32_i32,
                key,
            );
        }
        rt::new_at(
            ((*this).array_() as *mut pair<i32, i32>).add((*this).size_),
            pair::<i32, i32>::__Cr_new_T_T_155_a811d(*key, 0),
        );
        &raw mut (*((*this).array_() as *mut pair<i32, i32>).add({
            let v_2 = (*this).size_;
            (*this).size_ = v_2.wrapping_add(1);
            v_2
        }))
        .second
    }

    #[inline(never)]
    pub unsafe fn base_ConvertToRealMap_6dfeb(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMap_2dbe_ConvertToRealMap_Storage::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(
                (&raw mut temp.array as *mut pair<i32, i32>).add(i),
                *((*this).array_() as *mut pair<i32, i32>).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = kUsingFullMapSentinel;
        unordered_map_add_item_initializer::call(&raw const (*this).functor_, &raw mut (*this).map_);
        // Insert elements into it.
        for i in 0..4usize {
            unordered_map_i32_i32::__Cr_insert_pair_const_i32_i32_ref_427ca(
                &raw mut (*this).map_ as *mut unordered_map_i32_i32,
                (&raw mut temp.array as *mut pair<i32, i32>).add(i),
            );
        }
    }
}

impl SmallMap_1524 {
    #[inline]
    pub unsafe fn base_op_index_i32_ref_c8900(this: *mut Self, key: *const i32) -> *mut i32 {
        let compare = rt::room!(__Cr_equal_to_7c429<i32>);
        if Self::UsingFullMap(this) {
            return unordered_map_i32_i32::__Cr_op_index_i32_ref_07983(
                &raw mut (*this).map_ as *mut unordered_map_i32_i32,
                key,
            );
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index = i.wrapping_sub(1);
            if compare.__Cr_call_T_T_const_d51b9((*((*this).array_() as *mut pair<i32, i32>).add(index)).first, *key) {
                return &raw mut (*((*this).array_() as *mut pair<i32, i32>).add(index)).second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 4 {
            Self::base_ConvertToRealMap_ec4fd(this);
            return unordered_map_i32_i32::__Cr_op_index_i32_ref_07983(
                &raw mut (*this).map_ as *mut unordered_map_i32_i32,
                key,
            );
        }
        rt::new_at(
            ((*this).array_() as *mut pair<i32, i32>).add((*this).size_),
            pair::<i32, i32>::__Cr_new_T_T_155_a811d(*key, 0),
        );
        &raw mut (*((*this).array_() as *mut pair<i32, i32>).add({
            let v_2 = (*this).size_;
            (*this).size_ = v_2.wrapping_add(1);
            v_2
        }))
        .second
    }

    #[inline(never)]
    pub unsafe fn base_ConvertToRealMap_ec4fd(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMap_1524_ConvertToRealMap_Storage::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(
                (&raw mut temp.array as *mut pair<i32, i32>).add(i),
                *((*this).array_() as *mut pair<i32, i32>).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = kUsingFullMapSentinel;
        rt::known((*this).functor_)(&raw mut (*this).map_);
        // Insert elements into it.
        for i in 0..4usize {
            unordered_map_i32_i32::__Cr_insert_pair_const_i32_i32_ref_427ca(
                &raw mut (*this).map_ as *mut unordered_map_i32_i32,
                (&raw mut temp.array as *mut pair<i32, i32>).add(i),
            );
        }
    }
}
