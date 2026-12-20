// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/persistent-map.h

use crate::lib::__tree::{
    __tree_const_iterator_5da7, __tree_const_iterator_c4c2, __tree_node___value_type_i32_i32_void_ptr,
    __tree_node___value_type_i32_u32_void_ptr,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::map::{__Cr_op_ne_T_T_02a41, __map_const_iterator, map_i32_i32_less_i32_9142, map_i32_u32_less_i32_e5b8};
use crate::lib::tuple::{make_tuple_i32_ref, tuple_i32_u32_u32};
use crate::src::base::hashing::hash;
use crate::src::compiler::persistent_map::{
    PersistentMap_HashValue, PersistentMap_KeyValue, PersistentMap_Set_Lambda, PersistentMap_i32_i32_FocusedTree,
    PersistentMap_i32_i32_iterator, PersistentMap_i32_u32_bad_hash_FocusedTree,
    PersistentMap_i32_u32_bad_hash_HashValue, PersistentMap_i32_u32_bad_hash_KeyValue,
    PersistentMap_i32_u32_bad_hash_Set_Lambda, PersistentMap_i32_u32_bad_hash_ZipIterable,
    PersistentMap_i32_u32_bad_hash_double_iterator, PersistentMap_i32_u32_bad_hash_iterator,
    compiler_PersistentMap_7814f, compiler_may_be_unequal_445ab, kRight,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::internal_ZoneMap_10317;
use crate::test_::unittests::compiler::persistent_unittest::PersistentMapTest_Zip_Test_TestBody_bad_hash;

impl compiler_may_be_unequal_445ab<i32> {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: i32, b: i32) -> bool { a != b }
}

impl compiler_may_be_unequal_445ab<u32> {
    #[inline]
    pub unsafe fn call_u32_ref(this: *mut Self, a: u32, b: u32) -> bool { a != b }
}

impl compiler_PersistentMap_7814f<i32> {
    #[inline]
    pub unsafe fn compiler_Get_i32_ref_const_c05b4(this: *const Self, key: *const i32) -> *const i32 {
        let key_hash = <PersistentMap_HashValue<i32, i32>>::new(rt::zeroed!(hash<i32>).call_i32_ref(*key));
        let tree = Self::FindHash(this, key_hash);
        Self::GetFocusedValue(this, tree, key)
    }

    #[inline]
    pub unsafe fn compiler_begin_const_57508(this: *const Self) -> PersistentMap_i32_i32_iterator {
        if (*this).tree_.is_null() {
            return Self::end(this);
        }
        PersistentMap_i32_i32_iterator::begin((*this).tree_, (*this).def_value_)
    }

    /// Add or overwrite an existing key-value pair.
    pub unsafe fn Set(this: *mut Self, key: i32, mut new_value: i32) {
        Self::compiler_Modify_Lambda_i32_Lambda_407_84d4b(
            this,
            key,
            PersistentMap_Set_Lambda::<i32, i32, hash<i32>> {
                new_value: &raw mut new_value,
                _of: std::marker::PhantomData,
            },
        );
    }

    /// Modify an entry in-place, avoiding repeated search.
    /// `F` is a functional that expects a `Value*` parameter to modify it.
    pub unsafe fn compiler_Modify_Lambda_i32_Lambda_407_84d4b(
        this: *mut Self,
        mut key: i32,
        f: PersistentMap_Set_Lambda<i32, i32>,
    ) {
        let key_hash = <PersistentMap_HashValue<i32, i32>>::new(rt::zeroed!(hash<i32>).call_i32_ref(key));
        rt::local!(path, __Cr_array_b7f31<*const PersistentMap_i32_i32_FocusedTree, 32>);
        let mut length: i32 = 0;
        let old = Self::FindHash_array_const_FocusedTree_ptr_32_ptr(this, key_hash, path, &raw mut length);
        let mut more: *mut internal_ZoneMap_10317<i32, i32> = std::ptr::null_mut::<internal_ZoneMap_10317<i32, i32>>();
        let old_value = Self::GetFocusedValue(this, old, &raw const key);
        let mut new_value = *old_value;
        <PersistentMap_Set_Lambda<i32, i32>>::call(&raw const f, &raw mut new_value);
        if !compiler_may_be_unequal_445ab::<i32>::call(
            &mut rt::zeroed!(compiler_may_be_unequal_445ab<i32>),
            *old_value,
            new_value,
        ) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null() && *<PersistentMap_KeyValue<i32, i32>>::key(&raw const (*old).key_value) == key)
        {
            more = Zone::internal_New_Zone_ptr_102_e56ef::<i32>((*this).zone_, (*this).zone_);
            if !(*old).more.is_null() {
                internal_ZoneMap_10317::<i32, i32>::op_assign(more, (*old).more);
            } else {
                map_i32_i32_less_i32_9142::__Cr_erase_i32_ref_8e599(
                    more as *mut map_i32_i32_less_i32_9142,
                    <PersistentMap_KeyValue<i32, i32>>::key(&raw const (*old).key_value),
                );
                map_i32_i32_less_i32_9142::__Cr_emplace_i32_ref_T_1185_cde59(
                    more as *mut map_i32_i32_less_i32_9142,
                    <PersistentMap_KeyValue<i32, i32>>::key(&raw const (*old).key_value),
                    <PersistentMap_KeyValue<i32, i32>>::value(&raw const (*old).key_value),
                );
            }
            map_i32_i32_less_i32_9142::__Cr_erase_i32_ref_8e599(more as *mut map_i32_i32_less_i32_9142, &raw const key);
            map_i32_i32_less_i32_9142::__Cr_emplace_i32_ref_T_1185_fd7fd::<*mut i32, *mut i32>(
                more as *mut map_i32_i32_less_i32_9142,
                &raw mut key,
                &raw mut new_value,
            );
        }
        let size: usize = size_of::<PersistentMap_i32_i32_FocusedTree>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const PersistentMap_i32_i32_FocusedTree>()),
        );
        let tree = rt::new_at(
            Zone::Allocate((*this).zone_, size) as *mut PersistentMap_i32_i32_FocusedTree,
            PersistentMap_i32_i32_FocusedTree {
                key_value: <PersistentMap_KeyValue<i32, i32>>::compiler_new_T_T_00b71(key, new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMap_i32_i32_FocusedTree>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMap_i32_i32_FocusedTree::path(tree, i) =
                *__Cr_array_b7f31::<*const PersistentMap_i32_i32_FocusedTree, 32>::op_index(path, i as usize);
            i = i.wrapping_add(1);
        }
        *this = Self::new_FocusedTree_ptr(tree, (*this).zone_, (*this).def_value_);
    }
}

impl compiler_PersistentMap_7814f<u32, PersistentMapTest_Zip_Test_TestBody_bad_hash> {
    #[inline]
    pub unsafe fn compiler_Get_i32_ref_const_58fee(this: *const Self, key: *const i32) -> *const u32 {
        let key_hash =
            PersistentMap_i32_u32_bad_hash_HashValue::new(PersistentMapTest_Zip_Test_TestBody_bad_hash::call(
                &mut rt::zeroed!(PersistentMapTest_Zip_Test_TestBody_bad_hash),
                *key as u32,
            ));
        let tree = Self::FindHash(this, key_hash);
        Self::GetFocusedValue(this, tree, key)
    }

    #[inline]
    pub unsafe fn compiler_begin_const_f8c73(this: *const Self) -> PersistentMap_i32_u32_bad_hash_iterator {
        if (*this).tree_.is_null() {
            return Self::end(this);
        }
        PersistentMap_i32_u32_bad_hash_iterator::begin_u32((*this).tree_, (*this).def_value_)
    }

    #[inline]
    pub unsafe fn Zip(this: *const Self, other: *const Self) -> PersistentMap_i32_u32_bad_hash_ZipIterable {
        PersistentMap_i32_u32_bad_hash_ZipIterable { a: *this, b: *other, _of: std::marker::PhantomData }
    }

    pub unsafe fn Set_u32(this: *mut Self, key: i32, mut new_value: u32) {
        Self::compiler_Modify_Lambda_i32_Lambda_407_af7ad(
            this,
            key,
            PersistentMap_i32_u32_bad_hash_Set_Lambda { new_value: &raw mut new_value, _of: std::marker::PhantomData },
        );
    }

    pub unsafe fn compiler_Modify_Lambda_i32_Lambda_407_af7ad(
        this: *mut Self,
        mut key: i32,
        f: PersistentMap_i32_u32_bad_hash_Set_Lambda,
    ) {
        let key_hash =
            PersistentMap_i32_u32_bad_hash_HashValue::new(PersistentMapTest_Zip_Test_TestBody_bad_hash::call(
                &mut rt::zeroed!(PersistentMapTest_Zip_Test_TestBody_bad_hash),
                key as u32,
            ));
        rt::local!(path, __Cr_array_b7f31<*const PersistentMap_i32_u32_bad_hash_FocusedTree, 32>);
        let mut length: i32 = 0;
        let old = Self::FindHash_array_const_FocusedTree_ptr_32_ptr(this, key_hash, path, &raw mut length);
        let mut more: *mut internal_ZoneMap_10317<i32, u32> = std::ptr::null_mut::<internal_ZoneMap_10317<i32, u32>>();
        let old_value = Self::GetFocusedValue(this, old, &raw const key);
        let mut new_value = *old_value;
        PersistentMap_i32_u32_bad_hash_Set_Lambda::call(&raw const f, &raw mut new_value);
        if !compiler_may_be_unequal_445ab::<u32>::call_u32_ref(
            &mut rt::zeroed!(compiler_may_be_unequal_445ab<u32>),
            *old_value,
            new_value,
        ) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null()
                && *PersistentMap_i32_u32_bad_hash_KeyValue::key(&raw const (*old).key_value) == key)
        {
            more = Zone::internal_New_Zone_ptr_102_e56ef::<u32>((*this).zone_, (*this).zone_);
            if !(*old).more.is_null() {
                internal_ZoneMap_10317::<i32, u32>::op_assign(more, (*old).more);
            } else {
                map_i32_u32_less_i32_e5b8::__Cr_erase_i32_ref_8e599(
                    more as *mut map_i32_u32_less_i32_e5b8,
                    PersistentMap_i32_u32_bad_hash_KeyValue::key(&raw const (*old).key_value),
                );
                map_i32_u32_less_i32_e5b8::__Cr_emplace_i32_ref_T_1185_cde59(
                    more as *mut map_i32_u32_less_i32_e5b8,
                    PersistentMap_i32_u32_bad_hash_KeyValue::key(&raw const (*old).key_value),
                    PersistentMap_i32_u32_bad_hash_KeyValue::value(&raw const (*old).key_value),
                );
            }
            map_i32_u32_less_i32_e5b8::__Cr_erase_i32_ref_8e599(more as *mut map_i32_u32_less_i32_e5b8, &raw const key);
            map_i32_u32_less_i32_e5b8::__Cr_emplace_i32_ref_T_1185_fd7fd::<*mut i32, *mut u32>(
                more as *mut map_i32_u32_less_i32_e5b8,
                &raw mut key,
                &raw mut new_value,
            );
        }
        let size: usize = size_of::<PersistentMap_i32_u32_bad_hash_FocusedTree>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const PersistentMap_i32_u32_bad_hash_FocusedTree>()),
        );
        let tree = rt::new_at(
            Zone::Allocate((*this).zone_, size) as *mut PersistentMap_i32_u32_bad_hash_FocusedTree,
            PersistentMap_i32_u32_bad_hash_FocusedTree {
                key_value: PersistentMap_i32_u32_bad_hash_KeyValue::compiler_new_T_T_00b71(key, new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMap_i32_u32_bad_hash_FocusedTree>(); 1],
                _of: std::marker::PhantomData,
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMap_i32_u32_bad_hash_FocusedTree::path(tree, i) =
                *__Cr_array_b7f31::<*const PersistentMap_i32_u32_bad_hash_FocusedTree, 32>::op_index(path, i as usize);
            i = i.wrapping_add(1);
        }
        *this = Self::new_FocusedTree_ptr(tree, (*this).zone_, (*this).def_value_);
    }
}

impl PersistentMap_i32_u32_bad_hash_ZipIterable {
    #[inline]
    pub unsafe fn compiler_begin_b76e7(this: *mut Self) -> PersistentMap_i32_u32_bad_hash_double_iterator {
        rt::local!(v_1, PersistentMap_i32_u32_bad_hash_double_iterator);
        PersistentMap_i32_u32_bad_hash_double_iterator::compiler_ctor_iterator_iterator_eb23f(v_1, compiler_PersistentMap_7814f::<u32, PersistentMapTest_Zip_Test_TestBody_bad_hash>::compiler_begin_const_f8c73(&raw const (*this).a), compiler_PersistentMap_7814f::<u32, PersistentMapTest_Zip_Test_TestBody_bad_hash>::compiler_begin_const_f8c73(&raw const (*this).b));
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_end_b2226(this: *mut Self) -> PersistentMap_i32_u32_bad_hash_double_iterator {
        rt::local!(v_1, PersistentMap_i32_u32_bad_hash_double_iterator);
        PersistentMap_i32_u32_bad_hash_double_iterator::compiler_ctor_iterator_iterator_eb23f(
            v_1,
            compiler_PersistentMap_7814f::<u32, PersistentMapTest_Zip_Test_TestBody_bad_hash>::end(
                &raw const (*this).a,
            ),
            compiler_PersistentMap_7814f::<u32, PersistentMapTest_Zip_Test_TestBody_bad_hash>::end(
                &raw const (*this).b,
            ),
        );
        *v_1
    }
}

impl PersistentMap_i32_i32_iterator {
    #[inline]
    pub unsafe fn compiler_op_inc_474ae(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current_.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current_).more.is_null() {
                __map_const_iterator::<__tree_const_iterator_5da7>::op_inc(&raw mut (*this).more_iter_);
                if __Cr_op_ne_T_T_02a41::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(
                    (*this).more_iter_,
                    map_i32_i32_less_i32_9142::end_const((*(*this).current_).more as *const map_i32_i32_less_i32_9142),
                ) {
                    return this;
                }
            }
            if (*this).level_ == 0 {
                Self::op_assign(this, &mut Self::end((*this).def_value_));
                return this;
            }
            (*this).level_ = (*this).level_.wrapping_sub(1);
            while (*(*this).current_).key_hash.op_index((*this).level_) == kRight
                || (*__Cr_array_b7f31::<*const PersistentMap_i32_i32_FocusedTree, 32>::op_index(
                    &raw mut (*this).path_,
                    (*this).level_ as usize,
                ))
                .is_null()
            {
                if (*this).level_ == 0 {
                    Self::op_assign(this, &mut Self::end((*this).def_value_));
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative = *__Cr_array_b7f31::<*const PersistentMap_i32_i32_FocusedTree, 32>::op_index(
                &raw mut (*this).path_,
                (*this).level_ as usize,
            );
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current_ = <compiler_PersistentMap_7814f<i32>>::FindLeftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path_,
            );
            if !(*(*this).current_).more.is_null() {
                (*this).more_iter_ = map_i32_i32_less_i32_9142::begin_const(
                    (*(*this).current_).more as *const map_i32_i32_less_i32_9142,
                );
            }
            if Self::compiler_op_deref_const_2ff3b(this).second != *Self::def_value(this) {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn begin(tree: *const PersistentMap_i32_i32_FocusedTree, def_value: i32) -> Self {
        rt::local!(i, Self);
        Self::ctor(i, def_value);
        (*i).current_ =
            <compiler_PersistentMap_7814f<i32>>::FindLeftmost(tree, &raw mut (*i).level_, &raw mut (*i).path_);
        if !(*(*i).current_).more.is_null() {
            (*i).more_iter_ =
                map_i32_i32_less_i32_9142::begin_const((*(*i).current_).more as *const map_i32_i32_less_i32_9142);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && Self::compiler_op_deref_const_2ff3b(i).second == def_value {
            Self::compiler_op_inc_474ae(i);
        }
        *i
    }
}

impl PersistentMap_i32_u32_bad_hash_iterator {
    #[inline]
    pub unsafe fn compiler_op_inc_667aa(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current_.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current_).more.is_null() {
                __map_const_iterator::<__tree_const_iterator_c4c2>::op_inc(&raw mut (*this).more_iter_);
                if __Cr_op_ne_T_T_02a41::<i32, u32, __tree_node___value_type_i32_u32_void_ptr>(
                    (*this).more_iter_,
                    map_i32_u32_less_i32_e5b8::end_const((*(*this).current_).more as *const map_i32_u32_less_i32_e5b8),
                ) {
                    return this;
                }
            }
            if (*this).level_ == 0 {
                Self::op_assign(this, &mut Self::end((*this).def_value_));
                return this;
            }
            (*this).level_ = (*this).level_.wrapping_sub(1);
            while (*(*this).current_).key_hash.op_index((*this).level_) == kRight
                || (*__Cr_array_b7f31::<*const PersistentMap_i32_u32_bad_hash_FocusedTree, 32>::op_index(
                    &raw mut (*this).path_,
                    (*this).level_ as usize,
                ))
                .is_null()
            {
                if (*this).level_ == 0 {
                    Self::op_assign(this, &mut Self::end((*this).def_value_));
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative =
                *__Cr_array_b7f31::<*const PersistentMap_i32_u32_bad_hash_FocusedTree, 32>::op_index(
                    &raw mut (*this).path_,
                    (*this).level_ as usize,
                );
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current_ =
                compiler_PersistentMap_7814f::<u32, PersistentMapTest_Zip_Test_TestBody_bad_hash>::FindLeftmost(
                    first_right_alternative,
                    &raw mut (*this).level_,
                    &raw mut (*this).path_,
                );
            if !(*(*this).current_).more.is_null() {
                (*this).more_iter_ = map_i32_u32_less_i32_e5b8::begin_const(
                    (*(*this).current_).more as *const map_i32_u32_less_i32_e5b8,
                );
            }
            if Self::compiler_op_deref_const_2ff3b(this).second != *Self::def_value(this) {
                break;
            }
        }
        this
    }

    #[inline]
    pub unsafe fn compiler_op_lt_iterator_ref_const_c6fb7(this: *const Self, other: *const Self) -> bool {
        if Self::is_end(this) {
            return false;
        }
        if Self::is_end(other) {
            return true;
        }
        if (*(*this).current_).key_hash.op_eq((*(*other).current_).key_hash) {
            Self::compiler_op_deref_const_2ff3b(this).first < Self::compiler_op_deref_const_2ff3b(other).first
        } else {
            (*(*this).current_).key_hash.op_lt((*(*other).current_).key_hash)
        }
    }

    #[inline]
    pub unsafe fn begin_u32(tree: *const PersistentMap_i32_u32_bad_hash_FocusedTree, def_value: u32) -> Self {
        rt::local!(i, Self);
        Self::ctor(i, def_value);
        (*i).current_ = compiler_PersistentMap_7814f::<u32, PersistentMapTest_Zip_Test_TestBody_bad_hash>::FindLeftmost(
            tree,
            &raw mut (*i).level_,
            &raw mut (*i).path_,
        );
        if !(*(*i).current_).more.is_null() {
            (*i).more_iter_ =
                map_i32_u32_less_i32_e5b8::begin_const((*(*i).current_).more as *const map_i32_u32_less_i32_e5b8);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && Self::compiler_op_deref_const_2ff3b(i).second == def_value {
            Self::compiler_op_inc_667aa(i);
        }
        *i
    }
}

impl PersistentMap_i32_u32_bad_hash_double_iterator {
    #[inline]
    pub unsafe fn compiler_op_deref_faed7(this: *mut Self) -> tuple_i32_u32_u32 {
        if (*this).first_current_ {
            let pair =
                PersistentMap_i32_u32_bad_hash_iterator::compiler_op_deref_const_2ff3b(&raw const (*this).first_);
            make_tuple_i32_ref(
                pair.first,
                pair.second,
                if (*this).second_current_ {
                    PersistentMap_i32_u32_bad_hash_iterator::compiler_op_deref_const_2ff3b(&raw const (*this).second_)
                        .second
                } else {
                    *PersistentMap_i32_u32_bad_hash_iterator::def_value(&raw mut (*this).second_)
                },
            )
        } else {
            let pair =
                PersistentMap_i32_u32_bad_hash_iterator::compiler_op_deref_const_2ff3b(&raw const (*this).second_);
            make_tuple_i32_ref(
                pair.first,
                *PersistentMap_i32_u32_bad_hash_iterator::def_value(&raw mut (*this).first_),
                pair.second,
            )
        }
    }

    #[inline]
    pub unsafe fn compiler_op_inc_d827b(this: *mut Self) -> *mut Self {
        if (*this).first_current_ {
            PersistentMap_i32_u32_bad_hash_iterator::compiler_op_inc_667aa(&raw mut (*this).first_);
        }
        if (*this).second_current_ {
            PersistentMap_i32_u32_bad_hash_iterator::compiler_op_inc_667aa(&raw mut (*this).second_);
        }
        {
            rt::local!(t_1, Self);
            Self::compiler_ctor_iterator_iterator_eb23f(t_1, (*this).first_, (*this).second_);
            Self::op_assign(this, t_1)
        }
    }

    #[inline]
    pub unsafe fn compiler_ctor_iterator_iterator_eb23f(
        this: *mut Self,
        first: PersistentMap_i32_u32_bad_hash_iterator,
        second: PersistentMap_i32_u32_bad_hash_iterator,
    ) {
        (*this).first_ = first;
        (*this).second_ = second;
        if PersistentMap_i32_u32_bad_hash_iterator::compiler_op_eq_iterator_ref_const_52e9f(
            &raw const (*this).first_,
            &raw const (*this).second_,
        ) {
            (*this).second_current_ = true;
            (*this).first_current_ = true;
        } else if PersistentMap_i32_u32_bad_hash_iterator::compiler_op_lt_iterator_ref_const_c6fb7(
            &raw const (*this).first_,
            &raw const (*this).second_,
        ) {
            (*this).first_current_ = true;
            (*this).second_current_ = false;
        } else {
            (*this).first_current_ = false;
            (*this).second_current_ = true;
        }
    }

    #[inline]
    pub unsafe fn compiler_op_ne_double_iterator_ref_32dd8(this: *mut Self, other: *const Self) -> bool {
        PersistentMap_i32_u32_bad_hash_iterator::compiler_op_ne_iterator_ref_const_c7d65(
            &raw const (*this).first_,
            &raw const (*other).first_,
        ) || PersistentMap_i32_u32_bad_hash_iterator::compiler_op_ne_iterator_ref_const_c7d65(
            &raw const (*this).second_,
            &raw const (*other).second_,
        )
    }
}
