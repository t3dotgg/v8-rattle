// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-list-inl.h, src/zone/zone-list.h

use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::core_::tunable::Call;
use crate::lib::algorithm::stable_sort;
use crate::src::ast::ast::Statement;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::address_region::New;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::regexp::experimental::experimental_interpreter::InterpreterThread;
use crate::src::regexp::regexp_ast::{CharacterRange, Tree};
use crate::src::regexp::regexp_compiler_tonode::SortConsecutiveAtomsClosure;
use crate::src::utils::memcopy::mem_copy;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::AssignMove;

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
    pub data: *mut T,
    pub capacity: i32,
    pub length: i32,
}

impl ZoneList<bool> {
    /// Construct a new ZoneList with the given capacity; the length is
    /// always zero. The capacity must be non-negative.
    #[inline]
    pub unsafe fn new_bool(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data: std::ptr::null_mut::<bool>(), capacity, length: 0 };
        if capacity > 0 {
            this.data = Zone::allocate_array_2::<bool>(zone, capacity as usize);
        } else {
            this.data = std::ptr::null_mut::<bool>();
        }
        this
    }

    // Include the non-inl header before the rest of the headers.

    /// Adds a copy of the given 'element' to the end of the list,
    /// expanding the list if necessary.
    pub unsafe fn add_bool(this: *mut Self, element: bool, zone: *mut Zone) {
        if (*this).length < (*this).capacity {
            *(*this).data.offset({
                let v = (*this).length;
                (*this).length = v.wrapping_add(1);
                v
            } as isize) = element;
        } else {
            Self::resize_add_bool(this, element, zone);
        }
    }

    /// Increase the capacity of a full list, and add an element.
    /// List must be full already.
    /// Use two layers of inlining so that the non-inlined function can
    /// use the same implementation as the inlined version.
    pub unsafe fn resize_add_bool(this: *mut Self, element: bool, zone: *mut Zone) {
        Self::resize_add_internal_bool(this, element, zone);
    }

    /// Inlined implementation of resize_add, shared by inlined and
    /// non-inlined versions of resize_add.
    pub unsafe fn resize_add_internal_bool(this: *mut Self, element: bool, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::resize_bool(this, new_capacity, zone);
        *(*this).data.offset({
            let v = (*this).length;
            (*this).length = v.wrapping_add(1);
            v
        } as isize) = temp;
    }

    /// Resize the list.
    pub unsafe fn resize_bool(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::allocate_array_2::<bool>(zone, new_capacity as usize);
        if (*this).length > 0 {
            mem_copy(
                new_data as *mut rt::c_void,
                (*this).data as *const rt::c_void,
                (*this).length as usize * size_of::<bool>(),
            );
        }
        if !(*this).data.is_null() {}
        (*this).data = new_data;
        (*this).capacity = new_capacity;
    }

    /// Added 'count' elements with the value 'value' and returns a
    /// vector that allows access to the elements. The vector is valid
    /// until the next change is made to this list.
    pub unsafe fn add_block(this: *mut Self, value: bool, count: i32, zone: *mut Zone) -> Vector<bool> {
        let start = (*this).length;
        for _ in 0..count {
            Self::add_bool(this, value, zone);
        }
        Vector::with_data((*this).data.offset(start as isize), count as usize)
    }
}

impl<T: Copy> ZoneList<T> {
    #[inline]
    pub unsafe fn new(capacity: i32, zone: *mut Zone) -> Self {
        let mut this = Self { data: std::ptr::null_mut::<T>(), capacity, length: 0 };
        if capacity > 0 {
            this.data = Zone::allocate_array::<T>(zone, capacity as usize);
        } else {
            this.data = std::ptr::null_mut::<T>();
        }
        this
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).data = std::ptr::null_mut::<T>();
        (*this).capacity = 0;
        (*this).length = 0;
        Self::assign_move(this, other);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        // We don't have a Zone object, so we'll have to drop the data array.
        // If this assert ever fails, consider calling Clear(Zone*) or
        // drop_and_clear() before the move assignment to make it explicit what's
        // happenning with the lvalue.
        (*this).data = (*other).data;
        (*this).capacity = (*other).capacity;
        (*this).length = (*other).length;
        Self::drop_and_clear(other);
        this
    }

    /// Returns a reference to the element at index i. This reference is not safe
    /// to use after operations that can change the list's backing store
    /// (e.g. Add).
    #[inline]
    pub unsafe fn index(this: *const Self, i: i32) -> *mut T { (*this).data.offset(i as isize) }

    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *mut T { Self::index(this, i) }

    #[inline]
    pub unsafe fn last(this: *const Self) -> *mut T { Self::at(this, (*this).length.wrapping_sub(1)) }

    #[inline]
    pub unsafe fn first(this: *const Self) -> *mut T { Self::at(this, 0) }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut T { (*this).data.add(0) }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut T { (*this).data.offset((*this).length as isize) }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const T { (*this).data.add(0) }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> *const T { (*this).data.offset((*this).length as isize) }

    #[inline(always)]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).length == 0 }

    #[inline(always)]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length }

    #[inline]
    pub unsafe fn to_vector(this: *const Self) -> Vector<T> {
        Vector::<T>::with_data((*this).data, (*this).length as usize)
    }

    #[inline]
    pub unsafe fn to_const_vector(this: *const Self) -> ConstVector<T> {
        ConstVector::<T>::with_data((*this).data, (*this).length as usize)
    }

    /// Clears the list but unlike Clear(), it doesn't free the storage memory.
    /// It's useful when the whole zone containing the backing store will be
    /// released but the list will be used further.
    #[inline(always)]
    pub unsafe fn drop_and_clear(this: *mut Self) {
        (*this).data = std::ptr::null_mut::<T>();
        (*this).capacity = 0;
        (*this).length = 0;
    }

    pub unsafe fn add_2(this: *mut Self, element: T, zone: *mut Zone) {
        if (*this).length < (*this).capacity {
            *(*this).data.offset({
                let v = (*this).length;
                (*this).length = v.wrapping_add(1);
                v
            } as isize) = element;
        } else {
            Self::resize_add(this, element, zone);
        }
    }

    pub unsafe fn add(this: *mut Self, element: *const T, zone: *mut Zone) {
        if (*this).length < (*this).capacity {
            let to = (*this).data.offset({
                let v = (*this).length;
                (*this).length = v.wrapping_add(1);
                v
            } as isize);
            *to = *element;
        } else {
            Self::resize_add(this, *element, zone);
        }
    }

    /// Add all the elements from the vector to this list.
    pub unsafe fn add_all_vector(this: *mut Self, other: ConstVector<T>, zone: *mut Zone) {
        let length = other.length();
        if length == 0 {
            return;
        }
        let result_length = (*this).length.wrapping_add(length);
        if (*this).capacity < result_length {
            Self::resize(this, result_length, zone);
        }
        rt::memcpy(
            (*this).data.offset((*this).length as isize) as *mut rt::c_void,
            other.begin() as *const rt::c_void,
            size_of::<T>().wrapping_mul(length as usize),
        );
        (*this).length = result_length;
    }

    pub unsafe fn resize_add(this: *mut Self, element: T, zone: *mut Zone) {
        Self::resize_add_internal(this, element, zone);
    }

    pub unsafe fn resize_add_internal(this: *mut Self, element: T, zone: *mut Zone) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        Self::resize(this, new_capacity, zone);
        *(*this).data.offset({
            let v = (*this).length;
            (*this).length = v.wrapping_add(1);
            v
        } as isize) = temp;
    }

    pub unsafe fn resize(this: *mut Self, new_capacity: i32, zone: *mut Zone) {
        let new_data = Zone::allocate_array::<T>(zone, new_capacity as usize);
        if (*this).length > 0 {
            mem_copy(
                new_data as *mut rt::c_void,
                (*this).data as *const rt::c_void,
                ((*this).length as usize).wrapping_mul(size_of::<T>()),
            );
        }
        if !(*this).data.is_null() {}
        (*this).data = new_data;
        (*this).capacity = new_capacity;
    }

    /// Overwrites the element at the specific index.
    pub unsafe fn set(this: *mut Self, index: i32, elm: T) { *(*this).data.offset(index as isize) = elm; }

    /// Drops all but the first 'pos' elements from the list.
    #[inline(always)]
    pub unsafe fn rewind(this: *mut Self, pos: i32) { (*this).length = pos; }
}

impl ZoneList<*const AstRawString> {
    /// Construct a new ZoneList by copying the elements of the given ZoneList.
    #[inline]
    pub unsafe fn with_other(other: *const Self, zone: *mut Zone) -> Self {
        let mut this = Self::new(Self::length(other), zone);
        Self::add_all(&raw mut this, other, zone);
        this
    }

    /// Add all the elements from the argument list to this list.
    pub unsafe fn add_all(this: *mut Self, other: *const Self, zone: *mut Zone) {
        Self::add_all_vector(this, Self::to_vector(other).to_ast_raw_string_ptr_vector(), zone);
    }
}

impl<T: Copy> ZoneList<*mut T> {
    /// Construct a new ZoneList by copying the elements of the given vector.
    #[inline]
    pub unsafe fn with_other_vector(other: ConstVector<*mut T>, zone: *mut Zone) -> Self {
        let mut this = Self::new(other.length(), zone);
        Self::add_all_vector(&raw mut this, other, zone);
        this
    }
}

impl<T: Copy> ZoneList<InterpreterThread<T>> {
    /// Removes the last element without deleting it even if T is a
    /// pointer type. Returns the removed element.
    #[inline(always)]
    pub unsafe fn remove_last(this: *mut Self) -> InterpreterThread<T> {
        Self::remove(this, (*this).length.wrapping_sub(1))
    }

    pub unsafe fn add_interpreter_thread(this: *mut Self, element: *const InterpreterThread<T>, zone: *mut Zone) {
        if (*this).length < (*this).capacity {
            InterpreterThread::<T>::assign(
                (*this).data.offset({
                    let v = (*this).length;
                    (*this).length = v.wrapping_add(1);
                    v
                } as isize),
                element,
            );
        } else {
            Self::resize_add_interpreter_thread(this, element, zone);
        }
    }

    pub unsafe fn resize_add_interpreter_thread(
        this: *mut Self,
        element: *const InterpreterThread<T>,
        zone: *mut Zone,
    ) {
        Self::resize_add_internal_interpreter_thread(this, element, zone);
    }

    pub unsafe fn resize_add_internal_interpreter_thread(
        this: *mut Self,
        element: *const InterpreterThread<T>,
        zone: *mut Zone,
    ) {
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul((*this).capacity));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = *element;
        Self::resize(this, new_capacity, zone);
        InterpreterThread::<T>::assign(
            (*this).data.offset({
                let v = (*this).length;
                (*this).length = v.wrapping_add(1);
                v
            } as isize),
            &raw const temp,
        );
    }

    /// Removes the i'th element without deleting it even if T is a
    /// pointer type; moves all elements above i "down". Returns the
    /// removed element.  This function's complexity is linear in the
    /// size of the list.
    pub unsafe fn remove(this: *mut Self, mut i: i32) -> InterpreterThread<T> {
        let element = *Self::at(this, i);
        (*this).length = (*this).length.wrapping_sub(1);
        while i < (*this).length {
            InterpreterThread::<T>::assign((*this).data.offset(i as isize), (*this).data.offset((i + 1) as isize));
            i += 1;
        }
        element
    }
}

impl ZoneList<u32> {
    #[inline]
    pub unsafe fn contains(this: *const Self, elm: *const u32) -> bool {
        for i in 0..(*this).length {
            if *(*this).data.offset(i as isize) == *elm {
                return true;
            }
        }
        false
    }
}

impl<T: Copy> New<i32, *mut Zone> for ZoneList<T> {
    #[inline(always)]
    unsafe fn new(capacity: i32, zone: *mut Zone) -> Self { ZoneList::<T>::new(capacity, zone) }
}

impl<T: Copy> ConstructCopy<*mut ZoneList<T>, 0, (), (), (), (), (), (), (), (), (), (), 0> for ZoneList<T> {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *mut Self) { ZoneList::<T>::construct_move(this, other) }
}

impl<T: Copy> AssignMove for ZoneList<T> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self { ZoneList::<T>::assign_move(this, other) }
}

impl ZoneList<CharacterRange> {
    pub unsafe fn add_all(this: *mut Self, other: *const Self, zone: *mut Zone) {
        Self::add_all_vector(this, Self::to_vector(other).to_character_range_vector(), zone);
    }
}

impl ZoneList<*mut Statement> {
    /// Inserts the element at the specific index.
    pub unsafe fn insert_at(this: *mut Self, index: i32, elm: *const *mut Statement, zone: *mut Zone) {
        Self::add_2(this, *elm, zone);
        let mut i = (*this).length.wrapping_sub(1);
        while i > index {
            *(*this).data.offset(i as isize) = *(*this).data.offset((i - 1) as isize);
            i -= 1;
        }
        *(*this).data.offset(index as isize) = *elm;
    }
}

impl ZoneList<*mut Tree> {
    pub unsafe fn stable_sort<CompareFunction: Copy>(this: *mut Self, cmp: CompareFunction, s: usize, l: usize)
    where
        ZoneListStableSortClosure<CompareFunction>: Call<*const *mut Tree, *const *mut Tree, bool>,
    {
        stable_sort::<*mut *mut Tree, ZoneListStableSortClosure<CompareFunction>, 128>(
            Self::begin(this).add(s),
            Self::begin(this).add(s).add(l),
            ZoneListStableSortClosure::<CompareFunction> { cmp },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneListStableSortClosure<CompareFunction> {
    pub cmp: CompareFunction,
}

impl ZoneListStableSortClosure<SortConsecutiveAtomsClosure> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const *mut Tree, b: *const *mut Tree) -> bool {
        SortConsecutiveAtomsClosure::call(&raw const (*this).cmp, a, b) < 0
    }
}

impl ZoneListStableSortClosureFn {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const *mut Tree, b: *const *mut Tree) -> bool {
        rt::known((*this).cmp)(a, b) < 0
    }
}

pub type ZoneListStableSortClosureFn =
    ZoneListStableSortClosure<Option<unsafe fn(*const *mut Tree, *const *mut Tree) -> i32>>;

impl Call<*const *mut Tree, *const *mut Tree, bool> for ZoneListStableSortClosure<SortConsecutiveAtomsClosure> {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: *const *mut Tree, b: *const *mut Tree) -> bool {
        ZoneListStableSortClosure::<SortConsecutiveAtomsClosure>::call(this, a, b)
    }
}

impl Call<*const *mut Tree, *const *mut Tree, bool> for ZoneListStableSortClosureFn {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: *const *mut Tree, b: *const *mut Tree) -> bool {
        ZoneListStableSortClosureFn::call(this, a, b)
    }
}
