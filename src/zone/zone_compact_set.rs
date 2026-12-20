// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-compact-set.h

use crate::experimental::redline::fast::scope::New;
use crate::lib::algorithm::{binary_search, copy, equal_with_last2, lower_bound};
use crate::lib::initializer_list::initializer_list;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::src::base::pointer_with_payload;
use crate::src::base::hashing::HashValue_2;
use crate::src::base::pointer_with_payload::PointerWithPayloadVoidZoneCompactSetTag;
use crate::src::base::small_vector::{Begin, End};
use crate::src::base::vector::Vector;
use crate::src::compiler::heap_refs::{MapRef, ObjectData, ZoneCompactSetTraitsMapRef, print_object_ref};
use crate::src::copies::lib::algorithm::sort_object_data;
use crate::src::handles::handles::PrintArrayType;
use crate::src::zone::zone::Zone;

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
    pub data: PointerWithPayloadVoidZoneCompactSetTag,
    pub _of: std::marker::PhantomData<T>,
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
            data: PointerWithPayloadVoidZoneCompactSetTag::with_payload(ZoneCompactSetTag::EmptyTag),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn is_empty(self) -> bool { pointer_with_payload::eq(self.data, Self::empty_value()) }

    #[inline]
    pub unsafe fn singleton<U: Copy>(self) -> *mut U {
        self.data.get_pointer_with_known_payload(ZoneCompactSetTag::SingletonTag) as *mut U
    }

    #[inline]
    pub unsafe fn new_list<U: Copy>(this: *mut Self, size: usize, zone: *mut Zone) -> *mut Vector<*mut U> {
        // We need to allocate both the List, and the backing store of the list, in
        // the zone, so that we have a List pointer and not an on-stack List (which
        // we can't use in the `data` pointer).
        Zone::make::<Vector<*mut U>>(
            zone,
            Vector::<*mut U>::with_data(Zone::allocate_array::<*mut U>(zone, size), size),
        )
    }

    #[inline]
    pub unsafe fn empty_value() -> PointerWithPayloadVoidZoneCompactSetTag {
        PointerWithPayloadVoidZoneCompactSetTag::with_pointer_and_payload::<*mut rt::c_void>(
            std::ptr::null_mut::<rt::c_void>(),
            ZoneCompactSetTag::EmptyTag,
        )
    }
}

impl ZoneCompactSet<MapRef> {
    #[inline]
    pub unsafe fn with_handle(handle: MapRef) -> Self {
        Self {
            data: PointerWithPayloadVoidZoneCompactSetTag::with_pointer_and_payload::<*mut rt::c_void>(
                ZoneCompactSetTraitsMapRef::handle_to_pointer(handle) as *mut rt::c_void,
                ZoneCompactSetTag::SingletonTag,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_handles(handles: initializer_list<MapRef>, zone: *mut Zone) -> Self {
        Self::with_first_map_ref(handles.begin(), handles.end(), zone)
    }

    #[inline]
    pub unsafe fn with_first_map_ref(first: *const MapRef, last: *const MapRef, zone: *mut Zone) -> Self {
        let mut this = Self { data: PointerWithPayloadVoidZoneCompactSetTag::new(), _of: std::marker::PhantomData };
        let size: isize = rt::ptr_diff(last, first);
        if size == 0 {
            this.data = Self::empty_value();
        } else if size == 1 {
            this.data = PointerWithPayloadVoidZoneCompactSetTag::with_pointer_and_payload::<*mut rt::c_void>(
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
            this.data = PointerWithPayloadVoidZoneCompactSetTag::with_pointer_and_payload::<*mut rt::c_void>(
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
        let mut this = Self { data: PointerWithPayloadVoidZoneCompactSetTag::new(), _of: std::marker::PhantomData };
        let size = last.sub(first);
        if size == 0 {
            this.data = Self::empty_value();
        } else if size == 1 {
            this.data = PointerWithPayloadVoidZoneCompactSetTag::with_pointer_and_payload::<*mut rt::c_void>(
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
            this.data = PointerWithPayloadVoidZoneCompactSetTag::with_pointer_and_payload::<*mut rt::c_void>(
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
        (*self.list()).size()
    }

    #[inline]
    pub unsafe fn at(self, i: usize) -> MapRef {
        if self.is_singleton() {
            return ZoneCompactSetTraitsMapRef::pointer_to_handle(self.singleton::<ObjectData>());
        }
        ZoneCompactSetTraitsMapRef::pointer_to_handle(*(*self.list()).at(i as i32 as usize))
    }

    #[inline]
    pub unsafe fn index(self, i: usize) -> MapRef { self.at(i) }

    #[inline]
    pub unsafe fn insert(this: *mut Self, handle: MapRef, zone: *mut Zone) {
        let value = ZoneCompactSetTraitsMapRef::handle_to_pointer(handle);
        if (*this).is_empty() {
            (*this).data = PointerWithPayloadVoidZoneCompactSetTag::with_pointer_and_payload::<*mut rt::c_void>(
                value as *mut rt::c_void,
                ZoneCompactSetTag::SingletonTag,
            );
        } else if (*this).is_singleton() {
            if (*this).singleton::<ObjectData>() == value {
                return;
            }
            let list = Self::new_list::<ObjectData>(this, 2, zone);
            if (*this).singleton::<ObjectData>() < value {
                *(*list).index(0) = (*this).singleton::<ObjectData>();
                *(*list).index(1) = value;
            } else {
                *(*list).index(0) = value;
                *(*list).index(1) = (*this).singleton::<ObjectData>();
            }
            (*this).data = PointerWithPayloadVoidZoneCompactSetTag::with_pointer_and_payload::<*mut rt::c_void>(
                list as *mut rt::c_void,
                ZoneCompactSetTag::ListTag,
            );
        } else {
            let current_list = (*this).list();
            let it = lower_bound::<*mut *mut ObjectData, *mut ObjectData>(
                (*current_list).begin(),
                (*current_list).end(),
                &raw const value,
            );
            if it != (*current_list).end() && *it == value {
                // Already in the list.
                return;
            }
            // Otherwise, lower_bound returned the insertion position to keep the list
            // sorted.
            // We need to copy the list to mutate it, so that trivial copies of the
            // data pointer don't observe changes to the list.
            // TODO(leszeks): Avoid copying on every insertion by introducing some
            // concept of mutable/immutable/frozen/CoW sets.
            let new_list = Self::new_list::<ObjectData>(this, (*current_list).size().wrapping_add(1), zone);
            let mut new_it = (*new_list).begin();
            new_it = copy::<*mut *mut ObjectData, *mut *mut ObjectData, *mut *mut ObjectData>(
                (*current_list).begin(),
                it,
                new_it,
            );
            let v = new_it;
            new_it = v.add(1);
            *v = value;
            new_it = copy::<*mut *mut ObjectData, *mut *mut ObjectData, *mut *mut ObjectData>(
                it,
                (*current_list).end(),
                new_it,
            );
            (*this).data = PointerWithPayloadVoidZoneCompactSetTag::with_pointer_and_payload::<*mut rt::c_void>(
                new_list as *mut rt::c_void,
                ZoneCompactSetTag::ListTag,
            );
        }
    }

    #[inline]
    pub unsafe fn union_(this: *mut Self, other: *const Self, zone: *mut Zone) {
        let mut i: usize = 0;
        while i < (*other).size() {
            Self::insert(this, (*other).at(i), zone);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn contains(self, other: Self) -> bool {
        if pointer_with_payload::eq(self.data, other.data) {
            return true;
        }
        if self.is_empty() {
            return false;
        }
        if other.is_empty() {
            return true;
        }
        if self.is_singleton() {
            return false;
        }
        let list = self.list();
        if other.is_singleton() {
            return binary_search::<*mut *mut ObjectData, *mut ObjectData>(
                (*list).begin(),
                (*list).end(),
                &other.singleton::<ObjectData>(),
            );
        }
        // For each element in the `other` list, find the matching element in this
        // list. Since both lists are sorted, each search candidate will be larger
        // than the previous, and each found element will be the lower bound for
        // the search of the next element.
        let mut it = (*list).begin();
        let range = other.list();
        for at_1 in rt::each((*range).begin(), (*range).end()) {
            let pointer = *at_1 as *const ObjectData;
            it = lower_bound::<*mut *mut ObjectData, *const ObjectData>(it, (*list).end(), &raw const pointer);
            if it == (*list).end() || *it as *const ObjectData != pointer {
                return false;
            }
        }
        true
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
        let list = (*this).list();
        binary_search::<*mut *mut ObjectData, *mut ObjectData>((*list).begin(), (*list).end(), &raw const pointer)
    }

    #[inline]
    pub unsafe fn remove(this: *mut Self, handle: MapRef, zone: *mut Zone) {
        if (*this).is_empty() {
            return;
        }
        let pointer = ZoneCompactSetTraitsMapRef::handle_to_pointer(handle);
        if (*this).is_singleton() {
            if (*this).singleton::<ObjectData>() == pointer {
                (*this).data = Self::empty_value();
            }
            return;
        }
        let current_list = (*this).list();
        let found_it = lower_bound::<*mut *mut ObjectData, *mut ObjectData>(
            (*current_list).begin(),
            (*current_list).end(),
            &raw const pointer,
        );
        if found_it == (*current_list).end() || *found_it != pointer {
            // Not in the list.
            return;
        }
        // Otherwise, lower_bound returned the location of the value.

        // Drop back down to singleton mode if the size will drops to 1 -- this is
        // needed to ensure that comparisons are correct. We never have to drop down
        // from list to zero size.
        if (*current_list).size() == 2 {
            let other_value: *mut ObjectData =
                if found_it == (*current_list).begin() { *(*current_list).at(1) } else { *(*current_list).at(0) };
            (*this).data = PointerWithPayloadVoidZoneCompactSetTag::with_pointer_and_payload::<*mut rt::c_void>(
                other_value as *mut rt::c_void,
                ZoneCompactSetTag::SingletonTag,
            );
            return;
        }
        // We need to copy the list to mutate it, so that trivial copies of the
        // data pointer don't observe changes to the list.
        let new_list = Self::new_list::<ObjectData>(this, (*current_list).size().wrapping_sub(1), zone);
        let mut new_it = (*new_list).begin();
        new_it = copy::<*mut *mut ObjectData, *mut *mut ObjectData, *mut *mut ObjectData>(
            (*current_list).begin(),
            found_it,
            new_it,
        );
        new_it = copy::<*mut *mut ObjectData, *mut *mut ObjectData, *mut *mut ObjectData>(
            found_it.add(1),
            (*current_list).end(),
            new_it,
        );
        (*this).data = PointerWithPayloadVoidZoneCompactSetTag::with_pointer_and_payload::<*mut rt::c_void>(
            new_list as *mut rt::c_void,
            ZoneCompactSetTag::ListTag,
        );
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).data = Self::empty_value(); }

    #[inline]
    pub unsafe fn is_singleton(self) -> bool {
        matches!(self.data.get_payload_zone_compact_set_tag_2(), ZoneCompactSetTag::SingletonTag)
    }

    #[inline]
    pub unsafe fn is_list(self) -> bool {
        matches!(self.data.get_payload_zone_compact_set_tag_2(), ZoneCompactSetTag::ListTag)
    }

    #[inline]
    pub unsafe fn list(self) -> *const Vector<*mut ObjectData> {
        self.data.get_pointer_with_known_payload(ZoneCompactSetTag::ListTag) as *const Vector<*mut ObjectData>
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
        let lhs_list = lhs.list();
        let rhs_list = rhs.list();
        return equal_with_last2::<*mut *mut ObjectData, *mut *mut ObjectData>(
            (*lhs_list).begin(),
            (*lhs_list).end(),
            (*rhs_list).begin(),
            (*rhs_list).end(),
        );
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
    pub const fn tag_map_ref(number: u32) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl<T: Copy> New for ZoneCompactSet<T> {
    #[inline(always)]
    unsafe fn new() -> Self { ZoneCompactSet::<T>::new() }
}

pub trait Eq<ContainerT>: Sized {
    unsafe fn eq(lhs: Self, rhs: Self) -> bool;
}

impl Eq<MapRef> for ZoneCompactSet<MapRef> {
    #[inline(always)]
    unsafe fn eq(lhs: Self, rhs: Self) -> bool { eq(lhs, rhs) }
}

impl HashValue_2<MapRef> for ZoneCompactSet<MapRef> {
    #[inline(always)]
    unsafe fn hash_value(set: Self) -> usize { hash_value(set) }
}

pub unsafe fn print_map_ref(os: *mut basic_ostream, set: ZoneCompactSet<MapRef>) -> *mut basic_ostream {
    let mut i: usize = 0;
    while i < set.size() {
        if i > 0 {
            print_str(os, c", ".as_ptr());
        }
        print_object_ref(os, set.at(i).base.base);
        i += 1;
    }
    os
}

impl PrintArrayType<ZoneCompactSet<MapRef>, MapRef> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_array_type(os: Self, set: ZoneCompactSet<MapRef>) -> Self { print_map_ref(os, set) }
}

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
        (*this).current = (*this).current.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn sub(self, other: Self) -> isize { self.current.wrapping_sub(other.current) as isize }

    #[inline]
    pub unsafe fn new(set: *const ZoneCompactSet<MapRef>, current: usize) -> Self { Self { set, current } }
}

impl Begin<*const ZoneCompactSet<MapRef>, ZoneCompactSetConstIterator> for ZoneCompactSet<MapRef> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> ZoneCompactSetConstIterator { ZoneCompactSet::<MapRef>::begin(this) }
}

impl End<*const ZoneCompactSet<MapRef>, ZoneCompactSetConstIterator> for ZoneCompactSet<MapRef> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> ZoneCompactSetConstIterator { ZoneCompactSet::<MapRef>::end(this) }
}
