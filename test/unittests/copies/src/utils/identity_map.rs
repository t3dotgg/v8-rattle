// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/identity-map.h

use std::marker::PhantomData;
use std::ptr;
use crate::src::base::logging::check;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::heap::Heap;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::TaggedObject;
use crate::src::utils::identity_map::{
    IdentityMapBase, IdentityMapIterator, IdentityMapVtable, IdentityMapZoneAllocationPolicy, IteratableScope,
};
use crate::src::zone::zone::ZoneAllocationPolicy;
use rt::{Place as _, Ptr, Text as _};

impl IdentityMapIterator<Ptr<rt::c_void>, ZoneAllocationPolicy, IdentityMapZoneAllocationPolicy<Ptr<rt::c_void>>> {
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().index = self.map.next_index(self.index);
        self.p()
    }

    #[inline]
    pub unsafe fn entry(self) -> Ptr<Ptr<rt::c_void>> { self.map.entry_at_index(self.index).cast() }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<Ptr<rt::c_void>> { self.entry() }
}

impl IteratableScope<Ptr<rt::c_void>, ZoneAllocationPolicy, IdentityMapZoneAllocationPolicy<Ptr<rt::c_void>>> {
    #[inline]
    pub unsafe fn new(map: Ptr<IdentityMapZoneAllocationPolicy<Ptr<rt::c_void>>>) -> Self {
        let this = Self { map, _of: PhantomData };
        check!(!this.map.is_iterable(), c"!map_->is_iterable()");
        this.map.enable_iteration();
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        check!(self.map.is_iterable(), c"map_->is_iterable()");
        self.map.disable_iteration();
    }

    #[inline]
    pub unsafe fn begin(
        &self,
    ) -> IdentityMapIterator<Ptr<rt::c_void>, ZoneAllocationPolicy, IdentityMapZoneAllocationPolicy<Ptr<rt::c_void>>>
    {
        IdentityMapIterator::new(self.map, self.map.next_index(-1))
    }

    #[inline]
    pub unsafe fn end(
        &self,
    ) -> IdentityMapIterator<Ptr<rt::c_void>, ZoneAllocationPolicy, IdentityMapZoneAllocationPolicy<Ptr<rt::c_void>>>
    {
        IdentityMapIterator::new(self.map, self.map.capacity())
    }
}

impl rt::Destroy
    for IteratableScope<Ptr<rt::c_void>, ZoneAllocationPolicy, IdentityMapZoneAllocationPolicy<Ptr<rt::c_void>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut IteratableScope<
            Ptr<rt::c_void>,
            ZoneAllocationPolicy,
            IdentityMapZoneAllocationPolicy<Ptr<rt::c_void>>,
        >,
    ) {
        IteratableScope::<Ptr<rt::c_void>, ZoneAllocationPolicy, IdentityMapZoneAllocationPolicy<Ptr<rt::c_void>>>::destroy(&*this)
    }
}

impl IdentityMapZoneAllocationPolicy<i32> {
    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>, allocator: ZoneAllocationPolicy) -> Self {
        let mut this = Self { base: IdentityMapBase::new(heap), allocator, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(IDENTITY_MAP_ZONE_ALLOCATION_POLICY_I32_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(IDENTITY_MAP_ZONE_ALLOCATION_POLICY_I32_VTABLE));
        self.clear();
        IdentityMapBase::destroy(self);
    }
}

impl IdentityMapZoneAllocationPolicy<Ptr<rt::c_void>> {
    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>, allocator: ZoneAllocationPolicy) -> Self {
        let mut this = Self { base: IdentityMapBase::new(heap), allocator, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(IDENTITY_MAP_ZONE_ALLOCATION_POLICY_VOID_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(IDENTITY_MAP_ZONE_ALLOCATION_POLICY_VOID_VTABLE));
        self.clear();
        IdentityMapBase::destroy(self);
    }

    #[inline]
    pub unsafe fn delete_with_key(
        &self,
        key: DirectHandle<Object, Handle<Object>>,
        deleted_value: Ptr<Ptr<rt::c_void>>,
    ) -> bool {
        self.delete_with_key_tagged(key.deref_object(), deleted_value)
    }

    #[inline]
    pub unsafe fn delete_with_key_tagged(&self, key: TaggedObject, deleted_value: Ptr<Ptr<rt::c_void>>) -> bool {
        let mut v: usize = 0;
        let deleted_something = self.delete_entry(key.ptr(), v.p());
        if !deleted_value.is_null() && deleted_something {
            *deleted_value.m() = *v.p().cast::<Ptr<rt::c_void>>();
        }
        deleted_something
    }
}

/// Implements an identity map from object addresses to a given value type {V}.
/// The map is robust w.r.t. garbage collection by synchronization with the
/// supplied {heap}.
///
///  * Keys are treated as strong roots.
///  * The value type {V} must be reinterpret_cast'able to {uintptr_t}
///  * The value type {V} must not be a heap type.
///
/// Note: IdentityMap methods must not be called during the mark-compact phase
/// since rehashing there may lead to incorrect results.
/// Note: When using IdentityMap in concurrent settings, be aware that reads
/// (e.g. `Find`) may trigger lazy rehashing and thus must be treated as write
/// operations wrt synchronization.
impl rt::Destroy for IdentityMapZoneAllocationPolicy<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut IdentityMapZoneAllocationPolicy<i32>) {
        IdentityMapZoneAllocationPolicy::<i32>::destroy(&*this)
    }
}

pub static IDENTITY_MAP_ZONE_ALLOCATION_POLICY_I32_VTABLE: rt::Const<(
    rt::VTable<IdentityMapVtable<i32, ZoneAllocationPolicy, IdentityMapZoneAllocationPolicy<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapVtable::<i32, ZoneAllocationPolicy, IdentityMapZoneAllocationPolicy<i32>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut IdentityMapBase).iterate(Ptr::new(p1)) },
        gc_epilogue_in_safepoint: |p0, p1| unsafe { Ptr::new(p0 as *mut IdentityMapBase).gc_epilogue_in_safepoint(p1) },
        new_pointer_array: |p0, p1, p2| unsafe { (*p0).new_pointer_array(p1, p2).raw() },
        delete_pointer_array: |p0, p1, p2| unsafe { (*p0).delete_pointer_array(Ptr::new(p1), p2) },
        _of: PhantomData,
    },
},));

pub static IDENTITY_MAP_ZONE_ALLOCATION_POLICY_VOID_VTABLE: rt::Const<(
    rt::VTable<
        IdentityMapVtable<Ptr<rt::c_void>, ZoneAllocationPolicy, IdentityMapZoneAllocationPolicy<Ptr<rt::c_void>>>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdentityMapVtable::<Ptr<rt::c_void>, ZoneAllocationPolicy, IdentityMapZoneAllocationPolicy<Ptr<rt::c_void>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        iterate: |p0, p1| unsafe { Ptr::new(p0 as *mut IdentityMapBase).iterate(Ptr::new(p1)) },
        gc_epilogue_in_safepoint: |p0, p1| unsafe { Ptr::new(p0 as *mut IdentityMapBase).gc_epilogue_in_safepoint(p1) },
        new_pointer_array: |p0, p1, p2| unsafe { (*p0).new_pointer_array(p1, p2).raw() },
        delete_pointer_array: |p0, p1, p2| unsafe { (*p0).delete_pointer_array(Ptr::new(p1), p2) },
        _of: PhantomData,
    },
},));
