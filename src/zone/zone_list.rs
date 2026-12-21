// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-list-inl.h, src/zone/zone-list.h

use crate::lib::algorithm::{CallWithValueAndValue, stable_sort};
use crate::src::ast::ast::Statement;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::small_vector::NewWithObject;
use crate::src::base::vector::Vector;
use crate::src::regexp::experimental::experimental_interpreter::InterpreterThread;
use crate::src::regexp::regexp_ast::Tree;
use crate::src::regexp::regexp_compiler_tonode::SortConsecutiveAtomsClosure;
use crate::src::utils::memcopy::mem_copy;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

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
    pub data: Ptr<T>,
    pub capacity: i32,
    pub length: i32,
}

impl<T: Copy> ZoneList<T> {
    /// Construct a new ZoneList with the given capacity; the length is
    /// always zero. The capacity must be non-negative.
    #[inline]
    pub unsafe fn new(capacity: i32, zone: Ptr<Zone>) -> Self {
        let mut this = Self { data: Ptr::null(), capacity, length: 0 };
        // DCHECK_GE(capacity, 0);
        if capacity > 0 {
            // DCHECK_NOT_NULL(zone);
            this.data = zone.allocate_array::<T>(capacity as usize);
        } else {
            this.data = Ptr::null();
        }
        this
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().data = Ptr::null();
        self.m().capacity = 0;
        self.m().length = 0;
        self.assign_move(other);
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        // We don't have a Zone object, so we'll have to drop the data array.
        // If this assert ever fails, consider calling Clear(Zone*) or
        // drop_and_clear() before the move assignment to make it explicit what's
        // happenning with the lvalue.
        // DCHECK_NULL(data);
        self.m().data = other.data;
        self.m().capacity = other.capacity;
        self.m().length = other.length;
        other.drop_and_clear();
        self.p()
    }

    /// Returns a reference to the element at index i. This reference is not safe
    /// to use after operations that can change the list's backing store
    /// (e.g. Add).
    #[inline]
    // DCHECK_LE(0, i);
    // DCHECK_GT(static_cast<unsigned>(length), static_cast<unsigned>(i));
    pub unsafe fn index(&self, i: i32) -> Ptr<T> { self.data.offset(i as isize) }

    #[inline]
    pub unsafe fn at(&self, i: i32) -> Ptr<T> { self.index(i) }

    #[inline]
    pub unsafe fn last(&self) -> Ptr<T> { self.at(self.length.wrapping_sub(1)) }

    #[inline]
    pub unsafe fn begin_mut(&self) -> Ptr<T> { self.data.add(0) }

    #[inline]
    pub unsafe fn end_mut(&self) -> Ptr<T> { self.data.offset(self.length as isize) }

    #[inline]
    pub unsafe fn begin(&self) -> Ptr<T> { self.data.add(0) }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<T> { self.data.offset(self.length as isize) }

    #[inline(always)]
    pub unsafe fn is_empty(&self) -> bool { self.length == 0 }

    #[inline(always)]
    pub unsafe fn length(&self) -> i32 { self.length }

    #[inline]
    pub unsafe fn to_vector(&self) -> Vector<T> { Vector::with_data(self.data, self.length as usize) }

    #[inline]
    pub unsafe fn to_const_vector(&self) -> Vector<T> { Vector::with_data(self.data, self.length as usize) }

    /// Clears the list but unlike Clear(), it doesn't free the storage memory.
    /// It's useful when the whole zone containing the backing store will be
    /// released but the list will be used further.
    #[inline(always)]
    pub unsafe fn drop_and_clear(&self) {
        self.m().data = Ptr::null();
        self.m().capacity = 0;
        self.m().length = 0;
    }

    // Include the non-inl header before the rest of the headers.

    /// Adds a copy of the given 'element' to the end of the list,
    /// expanding the list if necessary.
    pub unsafe fn add_2(&self, element: T, zone: Ptr<Zone>) {
        if self.length < self.capacity {
            *self
                .data
                .offset({
                    let v = self.length;
                    self.m().length = v.wrapping_add(1);
                    v
                } as isize)
                .m() = element;
        } else {
            self.resize_add(element, zone);
        }
    }

    pub unsafe fn add(&self, element: Ptr<T>, zone: Ptr<Zone>) {
        if self.length < self.capacity {
            let to = self.data.offset({
                let v = self.length;
                self.m().length = v.wrapping_add(1);
                v
            } as isize);
            *to.m() = *element;
        } else {
            self.resize_add(*element, zone);
        }
    }

    /// Add all the elements from the argument list to this list.
    pub unsafe fn add_all(&self, other: Ptr<Self>, zone: Ptr<Zone>) {
        self.add_all_vector(other.to_vector().to_vector(), zone);
    }

    /// Add all the elements from the vector to this list.
    pub unsafe fn add_all_vector(&self, other: Vector<T>, zone: Ptr<Zone>) {
        let length = other.length();
        if length == 0 {
            return;
        }
        let result_length = self.length.wrapping_add(length);
        if self.capacity < result_length {
            self.resize(result_length, zone);
        }
        rt::memcpy(
            self.data.offset(self.length as isize).cast::<rt::c_void>(),
            other.begin().cast::<rt::c_void>(),
            size_of::<T>().wrapping_mul(length as usize),
        );
        self.m().length = result_length;
    }

    /// Increase the capacity of a full list, and add an element.
    /// List must be full already.
    /// Use two layers of inlining so that the non-inlined function can
    /// use the same implementation as the inlined version.
    pub unsafe fn resize_add(&self, element: T, zone: Ptr<Zone>) { self.resize_add_internal(element, zone); }

    /// Inlined implementation of resize_add, shared by inlined and
    /// non-inlined versions of resize_add.
    pub unsafe fn resize_add_internal(&self, element: T, zone: Ptr<Zone>) {
        // DCHECK(length >= capacity);
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul(self.capacity));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = element;
        self.resize(new_capacity, zone);
        *self
            .data
            .offset({
                let v = self.length;
                self.m().length = v.wrapping_add(1);
                v
            } as isize)
            .m() = temp;
    }

    /// Resize the list.
    pub unsafe fn resize(&self, new_capacity: i32, zone: Ptr<Zone>) {
        // DCHECK_LE(length, new_capacity);
        let new_data = zone.allocate_array::<T>(new_capacity as usize);
        if self.length > 0 {
            mem_copy(new_data.cast(), self.data.cast(), (self.length as usize).wrapping_mul(size_of::<T>()));
        }
        if !self.data.is_null() {}
        self.m().data = new_data;
        self.m().capacity = new_capacity;
    }

    /// Overwrites the element at the specific index.
    pub unsafe fn set(&self, index: i32, elm: T) {
        // DCHECK(index >= 0 && index <= length);
        *self.data.offset(index as isize).m() = elm;
    }

    /// Drops all but the first 'pos' elements from the list.
    #[inline(always)]
    pub unsafe fn rewind(&self, pos: i32) {
        // DCHECK(0 <= pos && pos <= length);
        self.m().length = pos;
    }
}

impl ZoneList<Ptr<AstRawString>> {
    /// Construct a new ZoneList by copying the elements of the given ZoneList.
    #[inline]
    pub unsafe fn with_other(other: Ptr<Self>, zone: Ptr<Zone>) -> Self {
        let this = Self::new(other.length(), zone);
        this.add_all(other, zone);
        this
    }
}

impl<T: Copy> ZoneList<Ptr<T>> {
    /// Construct a new ZoneList by copying the elements of the given vector.
    #[inline]
    pub unsafe fn with_other_vector(other: Vector<Ptr<T>>, zone: Ptr<Zone>) -> Self {
        let this = Self::new(other.length(), zone);
        this.add_all_vector(other, zone);
        this
    }

    #[inline]
    pub unsafe fn first(&self) -> Ptr<Ptr<T>> { self.at(0) }
}

impl<T: Copy> ZoneList<InterpreterThread<T>> {
    /// Removes the last element without deleting it even if T is a
    /// pointer type. Returns the removed element.
    #[inline(always)]
    pub unsafe fn remove_last(&self) -> InterpreterThread<T> { self.remove(self.length.wrapping_sub(1)) }

    pub unsafe fn add_interpreter_thread(&self, element: Ptr<InterpreterThread<T>>, zone: Ptr<Zone>) {
        if self.length < self.capacity {
            self.data
                .offset({
                    let v = self.length;
                    self.m().length = v.wrapping_add(1);
                    v
                } as isize)
                .assign(element);
        } else {
            self.resize_add_interpreter_thread(element, zone);
        }
    }

    pub unsafe fn resize_add_interpreter_thread(&self, element: Ptr<InterpreterThread<T>>, zone: Ptr<Zone>) {
        self.resize_add_internal_interpreter_thread(element, zone);
    }

    pub unsafe fn resize_add_internal_interpreter_thread(&self, element: Ptr<InterpreterThread<T>>, zone: Ptr<Zone>) {
        // DCHECK(length >= capacity);
        // Grow the list capacity by 100%, but make sure to let it grow
        // even when the capacity is zero (possible initial case).
        let new_capacity: i32 = 1i32.wrapping_add(2i32.wrapping_mul(self.capacity));
        // Since the element reference could be an element of the list, copy
        // it out of the old backing storage before resizing.
        let temp = *element;
        self.resize(new_capacity, zone);
        self.data
            .offset({
                let v = self.length;
                self.m().length = v.wrapping_add(1);
                v
            } as isize)
            .assign(temp.p());
    }

    /// Removes the i'th element without deleting it even if T is a
    /// pointer type; moves all elements above i "down". Returns the
    /// removed element.  This function's complexity is linear in the
    /// size of the list.
    pub unsafe fn remove(&self, mut i: i32) -> InterpreterThread<T> {
        let element = *self.at(i);
        self.m().length = self.length.wrapping_sub(1);
        while i < self.length {
            self.data.offset(i as isize).assign(self.data.offset((i + 1) as isize));
            i += 1;
        }
        element
    }
}

impl ZoneList<u32> {
    #[inline]
    pub unsafe fn contains(&self, elm: Ptr<u32>) -> bool {
        for i in 0..self.length {
            if *self.data.offset(i as isize) == *elm {
                return true;
            }
        }
        false
    }
}

impl<T: Copy> NewWithObject<i32, Ptr<Zone>> for ZoneList<T> {
    #[inline(always)]
    unsafe fn new(capacity: i32, zone: Ptr<Zone>) -> Self { ZoneList::<T>::new(capacity, zone) }
}

impl ZoneList<bool> {
    /// Added 'count' elements with the value 'value' and returns a
    /// vector that allows access to the elements. The vector is valid
    /// until the next change is made to this list.
    pub unsafe fn add_block(&self, value: bool, count: i32, zone: Ptr<Zone>) -> Vector<bool> {
        let start = self.length;
        for _ in 0..count {
            self.add_2(value, zone);
        }
        Vector::with_data(self.data.offset(start as isize), count as usize)
    }
}

impl ZoneList<Ptr<Statement>> {
    /// Inserts the element at the specific index.
    pub unsafe fn insert_at(&self, index: i32, elm: Ptr<Ptr<Statement>>, zone: Ptr<Zone>) {
        // DCHECK(index >= 0 && index <= length);
        self.add_2(*elm, zone);
        let mut i = self.length.wrapping_sub(1);
        while i > index {
            *self.data.offset(i as isize).m() = *self.data.offset((i - 1) as isize);
            i -= 1;
        }
        *self.data.offset(index as isize).m() = *elm;
    }
}

impl ZoneList<Ptr<Tree>> {
    pub unsafe fn stable_sort<CompareFunction: Copy>(&self, cmp: CompareFunction, s: usize, l: usize)
    where
        StableSortClosure<CompareFunction>: CallWithValueAndValue,
    {
        stable_sort::<_, _, 128>(
            self.begin_mut().add(s),
            self.begin_mut().add(s).add(l),
            StableSortClosure::<CompareFunction> { cmp },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StableSortClosure<CompareFunction> {
    pub cmp: CompareFunction,
}

impl StableSortClosure<SortConsecutiveAtomsClosure> {
    #[inline]
    pub unsafe fn call(&self, a: Ptr<Ptr<Tree>>, b: Ptr<Ptr<Tree>>) -> bool { self.cmp.call(a, b) < 0 }
}

impl StableSortClosure<Option<unsafe fn(*const Ptr<Tree>, *const Ptr<Tree>) -> i32>> {
    #[inline]
    pub unsafe fn call(&self, a: Ptr<Ptr<Tree>>, b: Ptr<Ptr<Tree>>) -> bool {
        rt::known(self.cmp)(a.raw(), b.raw()) < 0
    }
}

rt::forward!(StableSortClosure<SortConsecutiveAtomsClosure> as CallWithValueAndValue: call(&self, a: Ptr<Ptr<Tree>>, b: Ptr<Ptr<Tree>>) -> bool = Self::call);
rt::forward!(StableSortClosure<Option<unsafe fn(*const Ptr<Tree>, *const Ptr<Tree>) -> i32>> as CallWithValueAndValue: call(&self, a: Ptr<Ptr<Tree>>, b: Ptr<Ptr<Tree>>) -> bool = Self::call);
