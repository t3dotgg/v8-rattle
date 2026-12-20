// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-compact-set.h

use crate::include::v8_maybe::New;
use crate::lib::algorithm::{binary_search, copy, equal_with_last2, lower_bound};
use crate::lib::functional::Eq;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ostream::{ostream, print_str};
use crate::src::base::pointer_with_payload;
use crate::src::base::hashing::HashValueWithCStr;
use crate::src::base::pointer_with_payload::PointerWithPayload;
use crate::src::base::string_format::OpShl;
use crate::src::base::vector::Vector;
use crate::src::compiler::heap_refs::{MapRef, ObjectData, ZoneCompactSetTraitsMapRef, print_object_ref};
use crate::src::copies::lib::algorithm::sort_object_data;
use crate::src::maglev::maglev_known_node_aspects::{Begin, End};
use crate::src::zone::zone::Zone;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::Ne;
use std::ptr;
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::unittests::zone::zone_compact_set_unittest::HandleLike;

/// A Zone-allocated set which has a compact encoding of zero and one values.
/// Two or more values will be stored as a sorted list, which is copied on write
/// to keep the ZoneCompactSet copy constructor trivial. Note that this means
/// that insertions past the first value will trigger an allocation and copy of
/// the existing elements -- ZoneCompactSet should be preferred for cases where
/// we mostly have only zero or one values.
///
/// T must be a Handle-like type with a specialization of ZoneCompactSetTraits.
/// In particular, it must be a trivial wrapper of a pointer to actual data --
/// ZoneCompactSet will store this pointer rather than the T type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSet<T> {
    pub data: PointerWithPayload<(), ZoneCompactSetTag, 2>,
    pub _of: PhantomData<T>,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ZoneCompactSetTag {
    SingletonTag = 0,
    EmptyTag = 1,
    ListTag = 2,
}

impl<T: Copy> ZoneCompactSet<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            data: PointerWithPayload::<(), ZoneCompactSetTag, 2>::with_payload(ZoneCompactSetTag::EmptyTag),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn is_empty(self) -> bool { pointer_with_payload::eq(self.data, Self::empty_value()) }

    #[inline]
    pub unsafe fn at<U: Copy, V: Copy>(self, i: usize) -> T
    where
        Self: IsSingleton,
        U: PointerToHandle<V, T>,
    {
        // DCHECK_NE(EmptyTag, data.get_payload());
        if <Self as IsSingleton>::is_singleton(self) {
            // DCHECK_EQ(0u, i);
            return <U as PointerToHandle<V, T>>::pointer_to_handle(self.singleton::<V>());
        }
        <U as PointerToHandle<V, T>>::pointer_to_handle(*(*self.list::<V>()).at(i as i32 as usize))
    }

    #[inline]
    pub unsafe fn insert<U: Copy, V: Copy>(this: *mut Self, handle: T, zone: *mut Zone)
    where
        U: HandleToPointer<T, V>,
        Self: IsSingleton,
    {
        let value = <U as HandleToPointer<T, V>>::handle_to_pointer(handle);
        if (*this).is_empty() {
            (*this).data =
                PointerWithPayload::with_pointer_and_payload(value as *mut rt::c_void, ZoneCompactSetTag::SingletonTag);
        } else if <Self as IsSingleton>::is_singleton(*this) {
            if (*this).singleton::<V>() == value {
                return;
            }
            let list = Self::new_list::<V>(this, 2, zone);
            if (*this).singleton::<V>() < value {
                *(*list).index(0) = (*this).singleton::<V>();
                *(*list).index(1) = value;
            } else {
                *(*list).index(0) = value;
                *(*list).index(1) = (*this).singleton::<V>();
            }
            (*this).data =
                PointerWithPayload::with_pointer_and_payload(list as *mut rt::c_void, ZoneCompactSetTag::ListTag);
        } else {
            let current_list = (*this).list::<V>();
            let it = lower_bound((*current_list).begin(), (*current_list).end(), &raw const value);
            if it != (*current_list).end() && *it == value {
                // Already in the list.
                return;
            }
            // Otherwise, lower_bound returned the insertion position to keep the list
            // sorted.
            // DCHECK(it == current_list->end() || *it > value);
            // We need to copy the list to mutate it, so that trivial copies of the
            // data pointer don't observe changes to the list.
            // TODO(leszeks): Avoid copying on every insertion by introducing some
            // concept of mutable/immutable/frozen/CoW sets.
            let new_list = Self::new_list::<V>(this, (*current_list).size().wrapping_add(1), zone);
            let mut new_it = (*new_list).begin();
            new_it = copy::<_, _, *mut *mut V>((*current_list).begin(), it, new_it);
            let v = new_it;
            new_it = v.add(1);
            *v = value;
            new_it = copy::<_, _, *mut *mut V>(it, (*current_list).end(), new_it);
            // DCHECK_EQ(new_it, new_list->end());
            // DCHECK(std::is_sorted(new_list->begin(), new_list->end()));
            (*this).data =
                PointerWithPayload::with_pointer_and_payload(new_list as *mut rt::c_void, ZoneCompactSetTag::ListTag);
        }
    }

    #[inline]
    pub unsafe fn contains<U: Copy>(self, other: Self) -> bool
    where
        Self: IsSingleton,
    {
        if pointer_with_payload::eq(self.data, other.data) {
            return true;
        }
        if self.is_empty() {
            return false;
        }
        if other.is_empty() {
            return true;
        }
        if <Self as IsSingleton>::is_singleton(self) {
            // DCHECK_IMPLIES(other.is_singleton(), other.singleton() != singleton());
            return false;
        }
        let list = self.list::<U>();
        // DCHECK(std::is_sorted(list->begin(), list->end()));
        if <Self as IsSingleton>::is_singleton(other) {
            return binary_search((*list).begin(), (*list).end(), &other.singleton::<U>());
        }
        // DCHECK(other.is_list());
        // DCHECK(std::is_sorted(other.list()->begin(), other.list()->end()));
        // For each element in the `other` list, find the matching element in this
        // list. Since both lists are sorted, each search candidate will be larger
        // than the previous, and each found element will be the lower bound for
        // the search of the next element.
        let mut it = (*list).begin();
        let range = other.list::<U>();
        for at_1 in rt::each((*range).begin(), (*range).end()) {
            let pointer = *at_1 as *const U;
            it = lower_bound(it, (*list).end(), &raw const pointer);
            if it == (*list).end() || *it as *const U != pointer {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn remove<U: Copy, V: Copy>(this: *mut Self, handle: T, zone: *mut Zone)
    where
        U: HandleToPointer<T, V>,
        Self: IsSingleton,
    {
        if (*this).is_empty() {
            return;
        }
        let pointer = <U as HandleToPointer<T, V>>::handle_to_pointer(handle);
        if <Self as IsSingleton>::is_singleton(*this) {
            if (*this).singleton::<V>() == pointer {
                (*this).data = Self::empty_value();
            }
            return;
        }
        let current_list = (*this).list::<V>();
        let found_it = lower_bound((*current_list).begin(), (*current_list).end(), &raw const pointer);
        if found_it == (*current_list).end() || *found_it != pointer {
            // Not in the list.
            return;
        }
        // Otherwise, lower_bound returned the location of the value.

        // Drop back down to singleton mode if the size will drops to 1 -- this is
        // needed to ensure that comparisons are correct. We never have to drop down
        // from list to zero size.
        // DCHECK_GE(current_list->size(), 2);
        if (*current_list).size() == 2 {
            let other_value: *mut V =
                if found_it == (*current_list).begin() { *(*current_list).at(1) } else { *(*current_list).at(0) };
            (*this).data = PointerWithPayload::with_pointer_and_payload(
                other_value as *mut rt::c_void,
                ZoneCompactSetTag::SingletonTag,
            );
            return;
        }
        // We need to copy the list to mutate it, so that trivial copies of the
        // data pointer don't observe changes to the list.
        let new_list = Self::new_list::<V>(this, (*current_list).size().wrapping_sub(1), zone);
        let mut new_it = (*new_list).begin();
        new_it = copy::<_, _, *mut *mut V>((*current_list).begin(), found_it, new_it);
        new_it = copy::<_, _, *mut *mut V>(found_it.add(1), (*current_list).end(), new_it);
        // DCHECK_EQ(new_it, new_list->end());
        // DCHECK(std::is_sorted(new_list->begin(), new_list->end()));
        (*this).data =
            PointerWithPayload::with_pointer_and_payload(new_list as *mut rt::c_void, ZoneCompactSetTag::ListTag);
    }

    #[inline]
    // DCHECK(is_list());
    pub unsafe fn list<U: Copy>(self) -> *const Vector<*mut U> {
        self.data.get_pointer_with_known_payload(ZoneCompactSetTag::ListTag) as *const Vector<*mut U>
    }

    #[inline]
    pub unsafe fn singleton<U: Copy>(self) -> *mut U {
        self.data.get_pointer_with_known_payload(ZoneCompactSetTag::SingletonTag) as *mut U
    }

    #[inline]
    pub unsafe fn new_list<U: Copy>(this: *mut Self, size: usize, zone: *mut Zone) -> *mut Vector<*mut U> {
        // We need to allocate both the List, and the backing store of the list, in
        // the zone, so that we have a List pointer and not an on-stack List (which
        // we can't use in the `data` pointer).
        Zone::make(zone, Vector::with_data(Zone::allocate_array::<*mut U>(zone, size), size))
    }

    #[inline]
    pub unsafe fn empty_value() -> PointerWithPayload<(), ZoneCompactSetTag, 2> {
        PointerWithPayload::with_pointer_and_payload::<*mut rt::c_void>(ptr::null_mut(), ZoneCompactSetTag::EmptyTag)
    }
}

impl ZoneCompactSet<MapRef> {
    #[inline]
    pub unsafe fn with_handle(handle: MapRef) -> Self {
        Self {
            data: PointerWithPayload::with_pointer_and_payload(
                ZoneCompactSetTraitsMapRef::handle_to_pointer(handle) as *mut rt::c_void,
                ZoneCompactSetTag::SingletonTag,
            ),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_handles(handles: initializer_list<MapRef>, zone: *mut Zone) -> Self {
        Self::with_first_map_ref(handles.begin(), handles.end(), zone)
    }

    #[inline]
    pub unsafe fn with_first_map_ref(first: *const MapRef, last: *const MapRef, zone: *mut Zone) -> Self {
        let mut this = Self { data: PointerWithPayload::new(), _of: PhantomData };
        let size: isize = rt::ptr_diff(last, first);
        if size == 0 {
            this.data = Self::empty_value();
        } else if size == 1 {
            this.data = PointerWithPayload::<(), ZoneCompactSetTag, 2>::with_pointer_and_payload(
                ZoneCompactSetTraitsMapRef::handle_to_pointer(*first) as *mut rt::c_void,
                ZoneCompactSetTag::SingletonTag,
            );
        } else {
            let list = Self::new_list::<ObjectData>(&raw mut this, size as usize, zone);
            let mut list_it = (*list).begin();
            let mut it = first;
            while it != last {
                *list_it = ZoneCompactSetTraitsMapRef::handle_to_pointer(*it);
                list_it = list_it.add(1);
                it = it.add(1);
            }
            sort_object_data((*list).begin(), (*list).end());
            this.data = PointerWithPayload::<(), ZoneCompactSetTag, 2>::with_pointer_and_payload(
                list as *mut rt::c_void,
                ZoneCompactSetTag::ListTag,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn with_first_const_iterator(
        first: ZoneCompactSetConstIterator,
        last: ZoneCompactSetConstIterator,
        zone: *mut Zone,
    ) -> Self {
        let mut this = Self { data: PointerWithPayload::new(), _of: PhantomData };
        let size = last.sub(first);
        if size == 0 {
            this.data = Self::empty_value();
        } else if size == 1 {
            this.data = PointerWithPayload::<(), ZoneCompactSetTag, 2>::with_pointer_and_payload(
                ZoneCompactSetTraitsMapRef::handle_to_pointer(first.deref()) as *mut rt::c_void,
                ZoneCompactSetTag::SingletonTag,
            );
        } else {
            let list = Self::new_list::<ObjectData>(&raw mut this, size as usize, zone);
            let mut list_it = (*list).begin();
            let mut it = first;
            while it.ne(last) {
                *list_it = ZoneCompactSetTraitsMapRef::handle_to_pointer(it.deref());
                list_it = list_it.add(1);
                ZoneCompactSetConstIterator::inc(&raw mut it);
            }
            sort_object_data((*list).begin(), (*list).end());
            this.data = PointerWithPayload::<(), ZoneCompactSetTag, 2>::with_pointer_and_payload(
                list as *mut rt::c_void,
                ZoneCompactSetTag::ListTag,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn clone(this: *const Self, zone: *mut Zone) -> Self {
        Self::with_first_const_iterator(Self::begin(this), Self::end(this), zone)
    }

    #[inline]
    pub unsafe fn size(self) -> usize {
        if self.is_empty() {
            return 0;
        }
        if self.is_singleton() {
            return 1;
        }
        (*self.list::<ObjectData>()).size()
    }

    #[inline]
    pub unsafe fn index(self, i: usize) -> MapRef { self.at::<ZoneCompactSetTraitsMapRef, ObjectData>(i) }

    #[inline]
    pub unsafe fn union_(this: *mut Self, other: *const Self, zone: *mut Zone) {
        let mut i: usize = 0;
        while i < (*other).size() {
            Self::insert::<ZoneCompactSetTraitsMapRef, ObjectData>(
                this,
                (*other).at::<ZoneCompactSetTraitsMapRef, ObjectData>(i),
                zone,
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn contains_handle(this: *const Self, handle: MapRef) -> bool {
        if (*this).is_empty() {
            return false;
        }
        let pointer = ZoneCompactSetTraitsMapRef::handle_to_pointer(handle);
        if (*this).is_singleton() {
            return (*this).singleton::<ObjectData>() == pointer;
        }
        let list = (*this).list::<ObjectData>();
        // DCHECK(std::is_sorted(list->begin(), list->end()));
        binary_search((*list).begin(), (*list).end(), &raw const pointer)
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).data = Self::empty_value(); }

    #[inline]
    pub unsafe fn is_singleton(self) -> bool {
        matches!(self.data.get_payload_zone_compact_set_tag(), ZoneCompactSetTag::SingletonTag)
    }

    #[inline]
    pub unsafe fn is_list(self) -> bool {
        matches!(self.data.get_payload_zone_compact_set_tag(), ZoneCompactSetTag::ListTag)
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> ZoneCompactSetConstIterator { ZoneCompactSetConstIterator::new(this, 0) }

    #[inline]
    pub unsafe fn end(this: *const Self) -> ZoneCompactSetConstIterator {
        ZoneCompactSetConstIterator::new(this, (*this).size())
    }
}

#[inline]
pub unsafe fn eq(lhs: ZoneCompactSet<MapRef>, rhs: ZoneCompactSet<MapRef>) -> bool {
    if pointer_with_payload::eq(lhs.data, rhs.data) {
        return true;
    }
    if lhs.is_list() && rhs.is_list() {
        let lhs_list = lhs.list::<ObjectData>();
        let rhs_list = rhs.list::<ObjectData>();
        return equal_with_last2((*lhs_list).begin(), (*lhs_list).end(), (*rhs_list).begin(), (*rhs_list).end());
    }
    false
}

#[inline]
pub unsafe fn ne(lhs: ZoneCompactSet<MapRef>, rhs: ZoneCompactSet<MapRef>) -> bool { !eq(lhs, rhs) }

#[inline]
pub unsafe fn hash_value(set: ZoneCompactSet<MapRef>) -> usize { set.data.raw() }

impl ZoneCompactSetTag {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw_map_ref(number: u32) -> Self {
        if number > Self::ListTag as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl<T: Copy> New for ZoneCompactSet<T> {
    #[inline(always)]
    unsafe fn new() -> Self { ZoneCompactSet::<T>::new() }
}

pub trait PointerToHandle<T, U>: Sized {
    unsafe fn pointer_to_handle(ptr: *mut T) -> U;
}

pub trait IsSingleton: Sized {
    unsafe fn is_singleton(this: Self) -> bool;
}

pub trait HandleToPointer<T, U>: Sized {
    unsafe fn handle_to_pointer(handle: T) -> *mut U;
}

rt::forward!(ZoneCompactSet<MapRef> as Eq<MapRef>: eq(lhs: Self, rhs: Self) -> bool = eq);
rt::forward!(ZoneCompactSet<MapRef> as HashValueWithCStr<MapRef>: hash_value(set: Self) -> usize = hash_value);
#[cfg(feature = "unittests")]
rt::forward!(ZoneCompactSet<HandleLike> as IsSingleton: is_singleton(this: Self) -> bool = Self::is_singleton);
rt::forward!(ZoneCompactSet<MapRef> as IsSingleton: is_singleton(this: Self) -> bool = Self::is_singleton);

pub unsafe fn print_map_ref(os: *mut ostream, set: ZoneCompactSet<MapRef>) -> *mut ostream {
    let mut i: usize = 0;
    while i < set.size() {
        if i > 0 {
            print_str(os, c", ".as_ptr());
        }
        print_object_ref(os, set.at::<ZoneCompactSetTraitsMapRef, ObjectData>(i).base.base);
        i += 1;
    }
    os
}

rt::forward!(*mut ostream as OpShl<ZoneCompactSet<MapRef>, MapRef>: op_shl(os: Self, set: ZoneCompactSet<MapRef>) -> Self = print_map_ref);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetConstIterator {
    pub set: *const ZoneCompactSet<MapRef>,
    pub current: usize,
}

impl ZoneCompactSetConstIterator {
    #[inline]
    pub unsafe fn deref(self) -> MapRef { (*self.set).index(self.current) }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.set == other.set && self.current == other.current }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        // DCHECK(current < set->size());
        (*this).current = (*this).current.wrapping_add(1);
        this
    }

    #[inline]
    // DCHECK_EQ(set, other.set);
    pub unsafe fn sub(self, other: Self) -> isize { self.current.wrapping_sub(other.current) as isize }

    #[inline]
    pub unsafe fn new(set: *const ZoneCompactSet<MapRef>, current: usize) -> Self { Self { set, current } }
}

rt::forward!(ZoneCompactSetConstIterator as Ne: ne(this: Self, other: Self) -> bool = Self::ne);
rt::forward!(ZoneCompactSet<MapRef> as Begin<*const ZoneCompactSet<MapRef>, ZoneCompactSetConstIterator>: begin(this: *const Self) -> ZoneCompactSetConstIterator = Self::begin);
rt::forward!(ZoneCompactSet<MapRef> as End<*const ZoneCompactSet<MapRef>, ZoneCompactSetConstIterator>: end(this: *const Self) -> ZoneCompactSetConstIterator = Self::end);
