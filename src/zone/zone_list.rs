// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-list-inl.h, src/zone/zone-list.h

use crate::lib::__algorithm::stable_sort::{
    __Cr_stable_sort_Tree_ptr_ptr_Lambda_Tree_ptr_ptr_Tree_ptr_ptr_Lambda_310_03e9d,
    __Cr_stable_sort_Tree_ptr_ptr_Lambda_Tree_ptr_ptr_Tree_ptr_ptr_Lambda_310_28c1f,
};
use crate::src::ast::ast::Statement;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::regexp::experimental::experimental_interpreter::NfaInterpreter_InterpreterThread;
use crate::src::regexp::regexp_ast::{CharacterRange, Tree};
use crate::src::regexp::regexp_compiler_tonode::Disjunction_SortConsecutiveAtoms_Lambda;
use crate::src::utils::memcopy::MemCopy;
use crate::src::zone::zone::Zone;

impl ZoneList<bool> {
    // Include the non-inl header before the rest of the headers.

    /// Adds a copy of the given 'element' to the end of the list,
    /// expanding the list if necessary.
    pub unsafe fn Add_bool_ref(this: *mut Self, element: bool, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            *(*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize) = element;
        } else {
            Self::ResizeAdd_bool_ref(this, element, zone);
        }
    }

    /// Increase the capacity of a full list, and add an element.
    /// List must be full already.
    /// Use two layers of inlining so that the non-inlined function can
    /// use the same implementation as the inlined version.
    pub unsafe fn ResizeAdd_bool_ref(this: *mut Self, element: bool, zone: *mut Zone) {
        Self::ResizeAddInternal_bool_ref(this, element, zone);
    }

    /// Inlined implementation of ResizeAdd, shared by inlined and
    /// non-inlined versions of ResizeAdd.
    pub unsafe fn ResizeAddInternal_bool_ref(this: *mut Self, element: bool, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::internal_Resize_i32_Zone_ptr_d34dc(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }

    /// Resize the list.
    pub unsafe fn internal_Resize_i32_Zone_ptr_d34dc(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::internal_AllocateArray_usize_115_61ec7::<bool>(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                (*this).length_ as usize * size_of::<bool>(),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }

    /// Added 'count' elements with the value 'value' and returns a
    /// vector that allows access to the elements. The vector is valid
    /// until the next change is made to this list.
    pub unsafe fn AddBlock(this: *mut Self, value: bool, count: i32, zone: *mut Zone) -> base_Vector_02473<bool> {
        let start = (*this).length_;
        for _ in 0..count {
            Self::Add_bool_ref(this, value, zone);
        }
        base_Vector_02473::<bool>::new_T_usize((*this).data_.offset(start as isize), count as usize)
    }

    /// Construct a new ZoneList with the given capacity; the length is
    /// always zero. The capacity must be non-negative.
    #[inline]
    pub unsafe fn internal_new_i32_Zone_ptr_a117b(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data_: std::ptr::null_mut::<bool>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::internal_AllocateArray_usize_115_61ec7::<bool>(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<bool>();
        }
        this
    }
}

impl<T: Copy> ZoneList<T> {
    pub unsafe fn internal_Add_T_Zone_ptr_b3f8d(this: *mut Self, element: T, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            *(*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize) = element;
        } else {
            Self::ResizeAdd(this, element, zone);
        }
    }

    pub unsafe fn internal_Add_T_Zone_ptr_a1ac3(this: *mut Self, element: *const T, zone: *mut Zone) {
        if (*this).length_ < (*this).capacity_ {
            let to_2 = (*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize);
            *to_2 = *element;
        } else {
            Self::ResizeAdd(this, *element, zone);
        }
    }

    /// Add all the elements from the vector to this list.
    pub unsafe fn AddAll(this: *mut Self, other: base_Vector_d161b<T>, zone: *mut Zone) {
        let length = other.length();
        if length == 0 {
            return;
        }
        let result_length = (*this).length_.wrapping_add(length);
        if (*this).capacity_ < result_length {
            Self::internal_Resize_i32_Zone_ptr_f44c3(this, result_length, zone);
        }
        rt::memcpy(
            (*this).data_.offset((*this).length_ as isize) as *mut rt::c_void,
            other.begin() as *const rt::c_void,
            size_of::<T>().wrapping_mul(length as usize),
        );
        (*this).length_ = result_length;
    }

    pub unsafe fn ResizeAdd(this: *mut Self, element: T, zone: *mut Zone) {
        Self::ResizeAddInternal(this, element, zone);
    }

    pub unsafe fn ResizeAddInternal(this: *mut Self, element: T, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::internal_Resize_i32_Zone_ptr_f44c3(this, new_capacity, zone);
        *(*this).data_.offset({
            let v_1 = (*this).length_;
            (*this).length_ = v_1.wrapping_add(1);
            v_1
        } as isize) = temp;
    }

    pub unsafe fn internal_Resize_i32_Zone_ptr_f44c3(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::internal_AllocateArray_usize_115_76b27::<T>(zone, new_capacity as usize);
        if (*this).length_ > 0 {
            MemCopy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                ((*this).length_ as usize).wrapping_mul(size_of::<T>()),
            );
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
    }

    /// Overwrites the element at the specific index.
    pub unsafe fn Set(this: *mut Self, index: i32, elm: T) { *(*this).data_.offset(index as isize) = elm; }

    /// Drops all but the first 'pos' elements from the list.
    #[inline(always)]
    pub unsafe fn Rewind(this: *mut Self, pos: i32) { (*this).length_ = pos; }

    #[inline]
    pub unsafe fn internal_new_i32_Zone_ptr_73e29(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data_: std::ptr::null_mut::<T>(), capacity_: capacity, length_: 0 };
        if capacity > 0 {
            this.data_ = Zone::internal_AllocateArray_usize_115_76b27::<T>(zone, capacity as usize);
        } else {
            this.data_ = std::ptr::null_mut::<T>();
        }
        this
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        (*this).data_ = std::ptr::null_mut::<T>();
        (*this).capacity_ = 0;
        (*this).length_ = 0;
        Self::op_assign(this, other);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        // We don't have a Zone object, so we'll have to drop the data_ array.
        // If this assert ever fails, consider calling Clear(Zone*) or
        // DropAndClear() before the move assignment to make it explicit what's
        // happenning with the lvalue.
        (*this).data_ = (*other).data_;
        (*this).capacity_ = (*other).capacity_;
        (*this).length_ = (*other).length_;
        Self::DropAndClear(other);
        this
    }

    /// Returns a reference to the element at index i. This reference is not safe
    /// to use after operations that can change the list's backing store
    /// (e.g. Add).
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: i32) -> *mut T { (*this).data_.offset(i as isize) }

    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut T { Self::op_index(this, i) }

    #[inline]
    pub unsafe fn last(this: *const Self) -> *mut T { Self::at(this, (*this).length_.wrapping_sub(1)) }

    #[inline]
    pub unsafe fn first(this: *const Self) -> *mut T { Self::at(this, 0) }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut T { (*this).data_.add(0) }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut T { (*this).data_.offset((*this).length_ as isize) }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const T { (*this).data_.add(0) }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> *const T { (*this).data_.offset((*this).length_ as isize) }

    #[inline(always)]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).length_ == 0 }

    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }

    #[inline]
    pub unsafe fn ToVector(this: *const Self) -> base_Vector_02473<T> {
        base_Vector_02473::<T>::new_T_usize((*this).data_, (*this).length_ as usize)
    }

    #[inline]
    pub unsafe fn ToConstVector(this: *const Self) -> base_Vector_d161b<T> {
        base_Vector_d161b::<T>::new_T_usize((*this).data_, (*this).length_ as usize)
    }

    /// Clears the list but unlike Clear(), it doesn't free the storage memory.
    /// It's useful when the whole zone containing the backing store will be
    /// released but the list will be used further.
    #[inline(always)]
    pub unsafe fn DropAndClear(this: *mut Self) {
        (*this).data_ = std::ptr::null_mut::<T>();
        (*this).capacity_ = 0;
        (*this).length_ = 0;
    }
}

impl<T: Copy> ZoneList<NfaInterpreter_InterpreterThread<T>> {
    pub unsafe fn Add_InterpreterThread_ref(
        this: *mut Self,
        element: *const NfaInterpreter_InterpreterThread<T>,
        zone: *mut Zone,
    ) {
        if (*this).length_ < (*this).capacity_ {
            NfaInterpreter_InterpreterThread::<T>::op_assign(
                (*this).data_.offset({
                    let v_1 = (*this).length_;
                    (*this).length_ = v_1.wrapping_add(1);
                    v_1
                } as isize),
                element,
            );
        } else {
            Self::ResizeAdd_InterpreterThread_ref(this, element, zone);
        }
    }

    pub unsafe fn ResizeAdd_InterpreterThread_ref(
        this: *mut Self,
        element: *const NfaInterpreter_InterpreterThread<T>,
        zone: *mut Zone,
    ) {
        Self::ResizeAddInternal_InterpreterThread_ref(this, element, zone);
    }

    pub unsafe fn ResizeAddInternal_InterpreterThread_ref(
        this: *mut Self,
        element: *const NfaInterpreter_InterpreterThread<T>,
        zone: *mut Zone,
    ) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity_));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = *element;
        Self::internal_Resize_i32_Zone_ptr_f44c3(this, new_capacity, zone);
        NfaInterpreter_InterpreterThread::<T>::op_assign(
            (*this).data_.offset({
                let v_1 = (*this).length_;
                (*this).length_ = v_1.wrapping_add(1);
                v_1
            } as isize),
            &raw const temp,
        );
    }

    /// Removes the i'th element without deleting it even if T is a
    /// pointer type; moves all elements above i "down". Returns the
    /// removed element.  This function's complexity is linear in the
    /// size of the list.
    pub unsafe fn internal_Remove_i32_baf93(this: *mut Self, mut i: i32) -> NfaInterpreter_InterpreterThread<T> {
        let element = *Self::at(this, i);
        (*this).length_ = (*this).length_.wrapping_sub(1);
        while i < (*this).length_ {
            NfaInterpreter_InterpreterThread::<T>::op_assign(
                (*this).data_.offset(i as isize),
                (*this).data_.offset((i + 1) as isize),
            );
            i += 1;
        }
        element
    }

    /// Removes the last element without deleting it even if T is a
    /// pointer type. Returns the removed element.
    #[inline(always)]
    pub unsafe fn RemoveLast(this: *mut Self) -> NfaInterpreter_InterpreterThread<T> {
        Self::internal_Remove_i32_baf93(this, (*this).length_.wrapping_sub(1))
    }
}

impl ZoneList<*const AstRawString> {
    /// Add all the elements from the argument list to this list.
    pub unsafe fn AddAll_ZoneList_const_AstRawString_ptr_ref(this: *mut Self, other: *const Self, zone: *mut Zone) {
        Self::AddAll(this, Self::ToVector(other).to_Vector_const_AstRawString_ptr_const_AstRawString_ptr(), zone);
    }

    /// Construct a new ZoneList by copying the elements of the given ZoneList.
    #[inline]
    pub unsafe fn new_ZoneList_const_AstRawString_ptr_ref(other: *const Self, zone: *mut Zone) -> Self {
        let mut this = Self::internal_new_i32_Zone_ptr_73e29(Self::length(other), zone);
        Self::AddAll_ZoneList_const_AstRawString_ptr_ref(&raw mut this, other, zone);
        this
    }
}

impl ZoneList<CharacterRange> {
    pub unsafe fn AddAll_ZoneList_CharacterRange_ref(this: *mut Self, other: *const Self, zone: *mut Zone) {
        Self::AddAll(this, Self::ToVector(other).to_Vector_const_CharacterRange_CharacterRange(), zone);
    }
}

impl ZoneList<*mut Statement> {
    /// Inserts the element at the specific index.
    pub unsafe fn InsertAt(this: *mut Self, index: i32, elm: *const *mut Statement, zone: *mut Zone) {
        Self::internal_Add_T_Zone_ptr_b3f8d(this, *elm, zone);
        let mut i = (*this).length_.wrapping_sub(1);
        while i > index {
            *(*this).data_.offset(i as isize) = *(*this).data_.offset((i - 1) as isize);
            i -= 1;
        }
        *(*this).data_.offset(index as isize) = *elm;
    }
}

impl ZoneList<*mut Tree> {
    pub unsafe fn StableSort_Lambda(this: *mut Self, cmp: Disjunction_SortConsecutiveAtoms_Lambda, s: usize, l: usize) {
        __Cr_stable_sort_Tree_ptr_ptr_Lambda_Tree_ptr_ptr_Tree_ptr_ptr_Lambda_310_03e9d(
            Self::begin(this).add(s),
            Self::begin(this).add(s).add(l),
            ZoneList_StableSort_Lambda::<Disjunction_SortConsecutiveAtoms_Lambda> { cmp },
        );
    }

    pub unsafe fn StableSort_fn(
        this: *mut Self,
        cmp: Option<unsafe fn(*const *mut Tree, *const *mut Tree) -> i32>,
        s: usize,
        l: usize,
    ) {
        __Cr_stable_sort_Tree_ptr_ptr_Lambda_Tree_ptr_ptr_Tree_ptr_ptr_Lambda_310_28c1f(
            Self::begin(this).add(s),
            Self::begin(this).add(s).add(l),
            ZoneList_Tree_ptr_StableSort_fn_Lambda { cmp },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList_StableSort_Lambda<CompareFunction> {
    pub cmp: CompareFunction,
}

pub type ZoneList_Tree_ptr_StableSort_fn_Lambda =
    ZoneList_StableSort_Lambda<Option<unsafe fn(*const *mut Tree, *const *mut Tree) -> i32>>;

impl ZoneList_StableSort_Lambda<Disjunction_SortConsecutiveAtoms_Lambda> {
    #[inline]
    pub unsafe fn internal_call_Tree_ptr_ref_Tree_ptr_ref_const_fe2c5(
        this: *const Self,
        a: *const *mut Tree,
        b: *const *mut Tree,
    ) -> bool {
        Disjunction_SortConsecutiveAtoms_Lambda::call(&raw const (*this).cmp, a, b) < 0
    }
}

impl ZoneList_Tree_ptr_StableSort_fn_Lambda {
    #[inline]
    pub unsafe fn internal_call_Tree_ptr_ref_Tree_ptr_ref_const_e9733(
        this: *const Self,
        a: *const *mut Tree,
        b: *const *mut Tree,
    ) -> bool {
        rt::known((*this).cmp)(a, b) < 0
    }
}

/// ZoneLists are growable lists with constant-time access to the elements.
/// The list itself and all its elements are supposed to be allocated in zone
/// memory. Unlike ZoneVector container, the ZoneList instance has minimal
/// possible size which makes it a good candidate for embedding into other
/// often-allocated zone objects.
///
/// Note, ZoneLists' elements cannot be deleted individually and the destructor
/// intentionally does not free the backing store. Because of the latter, the
/// ZoneList must not be used outsize of zone memory. Consider using ZoneVector
/// or other containers instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneList<T> {
    pub data_: *mut T,
    pub capacity_: i32,
    pub length_: i32,
}

impl<T: Copy> ZoneList<*mut T> {
    /// Construct a new ZoneList by copying the elements of the given vector.
    #[inline]
    pub unsafe fn new(other: base_Vector_d161b<*mut T>, zone: *mut Zone) -> Self {
        let mut this = Self::internal_new_i32_Zone_ptr_73e29(other.length(), zone);
        Self::AddAll(&raw mut this, other, zone);
        this
    }
}

impl ZoneList<u32> {
    #[inline]
    pub unsafe fn Contains(this: *const Self, elm: *const u32) -> bool {
        for i in 0..(*this).length_ {
            if *(*this).data_.offset(i as isize) == *elm {
                return true;
            }
        }
        false
    }
}
