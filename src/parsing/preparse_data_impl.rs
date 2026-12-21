// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/preparse-data-impl.h

use std::ptr;
use crate::include::v8_maybe::New;
use crate::lib::memory::{UniquePtrByteData, UniquePtrByteData_2, default_delete, unique_ptr};
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::ast::scopes::DeclarationScope;
use crate::src::common::globals::LanguageMode;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::shared_function_info::PreparseData;
use crate::src::objects::tagged::Tagged;
use crate::src::parsing::preparse_data::{
    ConsumedPreparseData, HasRemainingBytes, PreparseDataBuilderByteData, ProducedPreparseData, ReadQuarter, ReadUint8,
    ReadVarint32,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

// Classes which are internal to prepared-scope-data.cc, but are exposed in
// a header for tests.

/// Wraps a ZoneVector<uint8_t> to have with functions named the same as
/// Tagged<PodArray<uint8_t>>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorWrapper {
    pub inner: ZoneVectorWrapperInner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorWrapperInner {
    pub data: Ptr<ZoneVector<u8>>,
}

impl ZoneVectorWrapperInner {
    #[inline]
    pub unsafe fn new() -> Self { Self { data: Ptr::null() } }

    #[inline]
    pub unsafe fn with_data(data: Ptr<ZoneVector<u8>>) -> Self { Self { data } }

    #[inline]
    pub unsafe fn data_length(self) -> i32 { self.data.size() as i32 }

    #[inline]
    pub unsafe fn get(self, index: i32) -> u8 { *self.data.at_mut(index as usize) }
}

impl ZoneVectorWrapper {
    #[inline]
    pub unsafe fn new() -> Self { Self { inner: ZoneVectorWrapperInner::new() } }

    #[inline]
    pub unsafe fn with_data(data: Ptr<ZoneVector<u8>>) -> Self {
        Self { inner: ZoneVectorWrapperInner::with_data(data) }
    }

    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<ZoneVectorWrapperInner> { self.inner.p() }
}

rt::leads!(ZoneVectorWrapper => ZoneVectorWrapperInner, |this| this.arrow());

rt::forward!(ZoneVectorWrapper as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseConsumedPreparseData<Data> {
    pub base: ConsumedPreparseData,
    pub scope_data:
        unique_ptr<BaseConsumedPreparseDataByteData<Data>, default_delete<BaseConsumedPreparseDataByteData<Data>>>,
    /// When consuming the data, these indexes point to the data we're going to
    /// consume next.
    pub child_index: i32,
    /// Those that weren't consumed so far, or -1 before the first one.
    pub remaining_skippable_functions: i32,
}

rt::derives!([Data: Copy] BaseConsumedPreparseData<Data>, base: ConsumedPreparseData);

impl BaseConsumedPreparseData<Tagged<PreparseData>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(BASE_CONSUMED_PREPARSE_DATA_PREPARSE_DATA_VTABLE));
        self.scope_data.destroy_2();
        ConsumedPreparseData::destroy(self);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ConsumedPreparseData::new(),
            scope_data: UniquePtrByteData::with_ptr(rt::new_at(
                rt::operator_new(size_of::<BaseConsumedPreparseDataByteData<Tagged<PreparseData>>>())
                    .cast::<BaseConsumedPreparseDataByteData<Tagged<PreparseData>>>(),
                BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::new(),
            )),
            child_index: 0,
            remaining_skippable_functions: -1,
        };
        this.vptr = Ptr::new(rt::table!(BASE_CONSUMED_PREPARSE_DATA_PREPARSE_DATA_VTABLE));
        this
    }
}

impl BaseConsumedPreparseData<ZoneVectorWrapper> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(BASE_CONSUMED_PREPARSE_DATA_ZONE_VECTOR_WRAPPER_VTABLE));
        self.scope_data.destroy_2();
        ConsumedPreparseData::destroy(self);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ConsumedPreparseData::new(),
            scope_data: UniquePtrByteData_2::with_ptr(rt::new_at(
                rt::operator_new(size_of::<BaseConsumedPreparseDataByteData<ZoneVectorWrapper>>())
                    .cast::<BaseConsumedPreparseDataByteData<ZoneVectorWrapper>>(),
                BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::new(),
            )),
            child_index: 0,
            remaining_skippable_functions: -1,
        };
        this.vptr = Ptr::new(rt::table!(BASE_CONSUMED_PREPARSE_DATA_ZONE_VECTOR_WRAPPER_VTABLE));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseConsumedPreparseDataByteData<Data> {
    pub data: Data,
    pub index: i32,
    pub stored_quarters: u8,
    pub stored_byte: u8,
}

/// Reading from the ByteData is only allowed when a ReadingScope is on the
/// stack. This ensures that we have a DisallowGarbageCollection in place
/// whenever ByteData holds a raw pointer into the heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadingScope<Data> {
    pub consumed_data: Ptr<BaseConsumedPreparseDataByteData<Data>>,
}

impl<Data: Copy> ReadingScope<Data> {
    #[inline]
    pub unsafe fn with_consumed_data(consumed_data: Ptr<BaseConsumedPreparseDataByteData<Data>>, data: Data) -> Self {
        let this = Self { consumed_data };
        consumed_data.m().data = data;
        this
    }

    #[inline]
    pub unsafe fn new<T: Copy>(parent: Ptr<BaseConsumedPreparseData<Data>>) -> Self
    where
        T: GetScopeData<Data>,
    {
        Self::with_consumed_data(parent.scope_data.get(), parent.cast::<T>().get_scope_data())
    }
}

impl<Data: Copy> BaseConsumedPreparseDataByteData<Data> {
    #[inline]
    pub unsafe fn position(self) -> i32 { self.index }

    #[inline]
    pub unsafe fn set_position(&self, position: i32) {
        // DCHECK_LE(position, data->data_length());
        self.m().index = position;
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        Data: New,
    {
        Self { data: <Data as New>::new(), index: 0, stored_quarters: 0, stored_byte: 0 }
    }
}

impl BaseConsumedPreparseDataByteData<Tagged<PreparseData>> {
    #[inline]
    // DCHECK(has_data);
    // DCHECK_LE(index, data->data_length());
    pub unsafe fn remaining_bytes(self) -> usize { self.data.data_length().wrapping_sub(self.index) as usize }

    #[inline]
    // DCHECK(has_data);
    pub unsafe fn has_remaining_bytes(self, bytes: usize) -> bool {
        self.index <= self.data.data_length() && bytes <= self.remaining_bytes()
    }

    #[inline]
    pub unsafe fn read_varint32(&self) -> i32 {
        // DCHECK(HasRemainingBytes(VARINT32_MIN_SIZE));
        // DCHECK_EQ(data->get(index++), VARINT32_MIN_SIZE);
        let mut value: i32 = 0;
        let mut has_another_byte = false;
        let mut shift: u32 = 0;
        loop {
            let byte = self.data.get({
                let v = self.index;
                self.m().index = v.wrapping_add(1);
                v
            });
            value |= ((byte & 0x7F) as i32).wrapping_shl(shift);
            shift = shift.wrapping_add(7);
            has_another_byte = (byte & 0x80) != 0;
            if !has_another_byte {
                break;
            }
        }
        // DCHECK_EQ(data->get(index++), kVarint32EndMarker);
        self.m().stored_quarters = 0;
        value
    }

    #[inline]
    pub unsafe fn read_uint8(&self) -> u8 {
        // DCHECK(has_data);
        // DCHECK(HasRemainingBytes(UINT8_SIZE));
        // Check that there indeed is a byte following.
        // DCHECK_EQ(data->get(index++), UINT8_SIZE);
        self.m().stored_quarters = 0;
        self.data.get({
            let v = self.index;
            self.m().index = v.wrapping_add(1);
            v
        })
    }

    #[inline]
    pub unsafe fn read_quarter(&self) -> u8 {
        // DCHECK(has_data);
        if self.stored_quarters == 0 {
            // DCHECK(HasRemainingBytes(UINT8_SIZE));
            // Check that there indeed are quarters following.
            // DCHECK_EQ(data->get(index++), kQuarterMarker);
            self.m().stored_byte = self.data.get({
                let v = self.index;
                self.m().index = v.wrapping_add(1);
                v
            });
            self.m().stored_quarters = 4;
        }
        // Read the first 2 bits from stored_byte.
        let result = ((self.stored_byte as i32 >> 6) & 3) as u8;
        // DCHECK_LE(result, 3);
        self.m().stored_quarters = self.stored_quarters.wrapping_sub(1);
        self.m().stored_byte <<= 2;
        result
    }
}

impl BaseConsumedPreparseDataByteData<ZoneVectorWrapper> {
    #[inline]
    // DCHECK(has_data);
    // DCHECK_LE(index, data->data_length());
    pub unsafe fn remaining_bytes(&self) -> usize { self.data.data_length().wrapping_sub(self.index) as usize }

    #[inline]
    // DCHECK(has_data);
    pub unsafe fn has_remaining_bytes(&self, bytes: usize) -> bool {
        self.index <= self.data.data_length() && bytes <= self.remaining_bytes()
    }

    #[inline]
    pub unsafe fn read_varint32(&self) -> i32 {
        // DCHECK(HasRemainingBytes(VARINT32_MIN_SIZE));
        // DCHECK_EQ(data->get(index++), VARINT32_MIN_SIZE);
        let mut value: i32 = 0;
        let mut has_another_byte = false;
        let mut shift: u32 = 0;
        loop {
            let object = self.data.arrow();
            let v = self.index;
            self.m().index = v.wrapping_add(1);
            let byte = object.get(v);
            value |= ((byte & 0x7F) as i32).wrapping_shl(shift);
            shift = shift.wrapping_add(7);
            has_another_byte = (byte & 0x80) != 0;
            if !has_another_byte {
                break;
            }
        }
        // DCHECK_EQ(data->get(index++), kVarint32EndMarker);
        self.m().stored_quarters = 0;
        value
    }

    #[inline]
    pub unsafe fn read_uint8(&self) -> u8 {
        // DCHECK(has_data);
        // DCHECK(HasRemainingBytes(UINT8_SIZE));
        // Check that there indeed is a byte following.
        // DCHECK_EQ(data->get(index++), UINT8_SIZE);
        self.m().stored_quarters = 0;
        let object = self.data.arrow();
        let v = self.index;
        self.m().index = v.wrapping_add(1);
        object.get(v)
    }

    #[inline]
    pub unsafe fn read_quarter(&self) -> u8 {
        // DCHECK(has_data);
        if self.stored_quarters == 0 {
            // DCHECK(HasRemainingBytes(UINT8_SIZE));
            // Check that there indeed are quarters following.
            // DCHECK_EQ(data->get(index++), kQuarterMarker);
            let object = self.data.arrow();
            let v = self.index;
            self.m().index = v.wrapping_add(1);
            self.m().stored_byte = object.get(v);
            self.m().stored_quarters = 4;
        }
        // Read the first 2 bits from stored_byte.
        let result = ((self.stored_byte as i32 >> 6) & 3) as u8;
        // DCHECK_LE(result, 3);
        self.m().stored_quarters = self.stored_quarters.wrapping_sub(1);
        self.m().stored_byte <<= 2;
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseConsumedPreparseDataVtable<Data> {
    pub destroy: unsafe fn(*mut BaseConsumedPreparseData<Data>),
    pub delete: unsafe fn(*mut BaseConsumedPreparseData<Data>),
    pub get_data_for_skippable_function: unsafe fn(
        *mut BaseConsumedPreparseData<Data>,
        *mut Zone,
        i32,
        *mut i32,
        *mut i32,
        *mut i32,
        *mut i32,
        *mut bool,
        *mut LanguageMode,
    ) -> *mut ProducedPreparseData,
    pub has_skippable_function_at: unsafe fn(*mut BaseConsumedPreparseData<Data>, i32) -> bool,
    pub restore_scope_allocation_data:
        unsafe fn(*mut BaseConsumedPreparseData<Data>, *mut DeclarationScope, *mut AstValueFactory, *mut Zone),
    pub get_scope_data: unsafe fn(*mut BaseConsumedPreparseData<Data>) -> Data,
    pub get_child_data: unsafe fn(*mut BaseConsumedPreparseData<Data>, *mut Zone, i32) -> *mut ProducedPreparseData,
}

pub static BASE_CONSUMED_PREPARSE_DATA_PREPARSE_DATA_VTABLE: rt::Const<(
    rt::VTable<BaseConsumedPreparseDataVtable<Tagged<PreparseData>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BaseConsumedPreparseDataVtable::<Tagged<PreparseData>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_data_for_skippable_function: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
            let p_ = (*p0).get_data_for_skippable_function::<OnHeapConsumedPreparseData>(
                Ptr::new(p1),
                p2,
                Ptr::new(p3),
                Ptr::new(p4),
                Ptr::new(p5),
                Ptr::new(p6),
                Ptr::new(p7),
                Ptr::new(p8),
            );
            p_.raw()
        },
        has_skippable_function_at: |p0, p1| unsafe {
            (*p0).has_skippable_function_at::<OnHeapConsumedPreparseData>(p1)
        },
        restore_scope_allocation_data: |p0, p1, p2, p3| unsafe {
            (*p0).restore_scope_allocation_data::<OnHeapConsumedPreparseData>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3))
        },
        get_scope_data: |p0| rt::pure_virtual(),
        get_child_data: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static BASE_CONSUMED_PREPARSE_DATA_ZONE_VECTOR_WRAPPER_VTABLE: rt::Const<(
    rt::VTable<BaseConsumedPreparseDataVtable<ZoneVectorWrapper>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BaseConsumedPreparseDataVtable::<ZoneVectorWrapper> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_data_for_skippable_function: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
            let p_ = (*p0).get_data_for_skippable_function::<ZoneConsumedPreparseData>(
                Ptr::new(p1),
                p2,
                Ptr::new(p3),
                Ptr::new(p4),
                Ptr::new(p5),
                Ptr::new(p6),
                Ptr::new(p7),
                Ptr::new(p8),
            );
            p_.raw()
        },
        has_skippable_function_at: |p0, p1| unsafe { (*p0).has_skippable_function_at::<ZoneConsumedPreparseData>(p1) },
        restore_scope_allocation_data: |p0, p1, p2, p3| unsafe {
            (*p0).restore_scope_allocation_data::<ZoneConsumedPreparseData>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3))
        },
        get_scope_data: |p0| rt::pure_virtual(),
        get_child_data: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub trait GetScopeData<T>: Sized {
    unsafe fn get_scope_data(&self) -> T;
}

rt::forward!(BaseConsumedPreparseDataByteData<Tagged<PreparseData>> as HasRemainingBytes: has_remaining_bytes(self, bytes: usize) -> bool = Self::has_remaining_bytes);
rt::forward!(BaseConsumedPreparseDataByteData<ZoneVectorWrapper> as HasRemainingBytes: has_remaining_bytes(&self, bytes: usize) -> bool = Self::has_remaining_bytes);
rt::forward!(BaseConsumedPreparseDataByteData<Tagged<PreparseData>> as ReadVarint32: read_varint32(&self) -> i32 = Self::read_varint32);
rt::forward!(BaseConsumedPreparseDataByteData<ZoneVectorWrapper> as ReadVarint32: read_varint32(&self) -> i32 = Self::read_varint32);
rt::forward!(BaseConsumedPreparseDataByteData<Tagged<PreparseData>> as ReadUint8: read_uint8(&self) -> u8 = Self::read_uint8);
rt::forward!(BaseConsumedPreparseDataByteData<ZoneVectorWrapper> as ReadUint8: read_uint8(&self) -> u8 = Self::read_uint8);
rt::forward!(BaseConsumedPreparseDataByteData<Tagged<PreparseData>> as ReadQuarter: read_quarter(&self) -> u8 = Self::read_quarter);
rt::forward!(BaseConsumedPreparseDataByteData<ZoneVectorWrapper> as ReadQuarter: read_quarter(&self) -> u8 = Self::read_quarter);

/// Implementation of ConsumedPreparseData for on-heap data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnHeapConsumedPreparseData {
    pub base: BaseConsumedPreparseData<Tagged<PreparseData>>,
    pub isolate: Ptr<LocalIsolate>,
    pub data: Handle_2<PreparseData>,
}

rt::derives!(OnHeapConsumedPreparseData, base: BaseConsumedPreparseData<Tagged<PreparseData>>);

impl OnHeapConsumedPreparseData {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<OnHeapConsumedPreparseDataVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { BaseConsumedPreparseData::<Tagged<PreparseData>>::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnHeapConsumedPreparseDataVtable {
    pub destroy: unsafe fn(*mut OnHeapConsumedPreparseData),
    pub delete: unsafe fn(*mut OnHeapConsumedPreparseData),
    pub get_data_for_skippable_function: unsafe fn(
        *mut OnHeapConsumedPreparseData,
        *mut Zone,
        i32,
        *mut i32,
        *mut i32,
        *mut i32,
        *mut i32,
        *mut bool,
        *mut LanguageMode,
    ) -> *mut ProducedPreparseData,
    pub has_skippable_function_at: unsafe fn(*mut OnHeapConsumedPreparseData, i32) -> bool,
    pub restore_scope_allocation_data:
        unsafe fn(*mut OnHeapConsumedPreparseData, *mut DeclarationScope, *mut AstValueFactory, *mut Zone),
    pub get_scope_data: unsafe fn(*mut OnHeapConsumedPreparseData) -> Tagged<PreparseData>,
    pub get_child_data: unsafe fn(*mut OnHeapConsumedPreparseData, *mut Zone, i32) -> *mut ProducedPreparseData,
}

pub static ON_HEAP_CONSUMED_PREPARSE_DATA_VTABLE: rt::Const<(rt::VTable<OnHeapConsumedPreparseDataVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OnHeapConsumedPreparseDataVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_data_for_skippable_function: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                let p_ = Ptr::new(p0 as *mut BaseConsumedPreparseData<Tagged<PreparseData>>)
                    .get_data_for_skippable_function::<OnHeapConsumedPreparseData>(
                        Ptr::new(p1),
                        p2,
                        Ptr::new(p3),
                        Ptr::new(p4),
                        Ptr::new(p5),
                        Ptr::new(p6),
                        Ptr::new(p7),
                        Ptr::new(p8),
                    );
                p_.raw()
            },
            has_skippable_function_at: |p0, p1| unsafe {
                Ptr::new(p0 as *mut BaseConsumedPreparseData<Tagged<PreparseData>>)
                    .has_skippable_function_at::<OnHeapConsumedPreparseData>(p1)
            },
            restore_scope_allocation_data: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut BaseConsumedPreparseData<Tagged<PreparseData>>)
                    .restore_scope_allocation_data::<OnHeapConsumedPreparseData>(
                        Ptr::new(p1),
                        Ptr::new(p2),
                        Ptr::new(p3),
                    )
            },
            get_scope_data: |p0| unsafe { (*p0).get_scope_data() },
            get_child_data: |p0, p1, p2| unsafe {
                let p_ = (*p0).get_child_data(Ptr::new(p1), p2);
                p_.raw()
            },
        },
    },));

/// A serialized PreparseData in zone memory (as apposed to being on-heap).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZonePreparseData {
    pub byte_data: ZoneVector<u8>,
    pub children: ZoneVector<Ptr<ZonePreparseData>>,
}

impl ZonePreparseData {
    #[inline]
    pub unsafe fn children_length(&self) -> i32 { self.children.size() as i32 }

    #[inline]
    pub unsafe fn get_child(&self, index: i32) -> Ptr<Self> { *self.children.index_mut(index as usize) }

    #[inline]
    pub unsafe fn set_child(&self, index: i32, child: Ptr<Self>) {
        rt::dcheck!(!child.is_null());
        *self.children.index_mut(index as usize).m() = child;
    }

    #[inline]
    pub unsafe fn byte_data(&self) -> Ptr<ZoneVector<u8>> { self.byte_data.p() }
}

impl PreparseDataBuilderByteData {
    #[inline]
    // DCHECK(is_finalized);
    pub unsafe fn copy_to_zone(&self, zone: Ptr<Zone>, children_length: i32) -> Ptr<ZonePreparseData> {
        zone.make_zone_preparse_data(zone, self.zone_byte_data.p(), children_length)
    }
}

/// Implementation of ConsumedPreparseData for PreparseData
/// serialized into zone memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneConsumedPreparseData {
    pub base: BaseConsumedPreparseData<ZoneVectorWrapper>,
    pub data: Ptr<ZonePreparseData>,
    pub scope_data_wrapper: ZoneVectorWrapper,
}

rt::derives!(ZoneConsumedPreparseData, base: BaseConsumedPreparseData<ZoneVectorWrapper>);

impl ZoneConsumedPreparseData {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ZoneConsumedPreparseDataVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { BaseConsumedPreparseData::<ZoneVectorWrapper>::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneConsumedPreparseDataVtable {
    pub destroy: unsafe fn(*mut ZoneConsumedPreparseData),
    pub delete: unsafe fn(*mut ZoneConsumedPreparseData),
    pub get_data_for_skippable_function: unsafe fn(
        *mut ZoneConsumedPreparseData,
        *mut Zone,
        i32,
        *mut i32,
        *mut i32,
        *mut i32,
        *mut i32,
        *mut bool,
        *mut LanguageMode,
    ) -> *mut ProducedPreparseData,
    pub has_skippable_function_at: unsafe fn(*mut ZoneConsumedPreparseData, i32) -> bool,
    pub restore_scope_allocation_data:
        unsafe fn(*mut ZoneConsumedPreparseData, *mut DeclarationScope, *mut AstValueFactory, *mut Zone),
    pub get_scope_data: unsafe fn(*mut ZoneConsumedPreparseData) -> ZoneVectorWrapper,
    pub get_child_data: unsafe fn(*mut ZoneConsumedPreparseData, *mut Zone, i32) -> *mut ProducedPreparseData,
}

pub static ZONE_CONSUMED_PREPARSE_DATA_VTABLE: rt::Const<(rt::VTable<ZoneConsumedPreparseDataVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ZoneConsumedPreparseDataVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_data_for_skippable_function: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                let p_ = Ptr::new(p0 as *mut BaseConsumedPreparseData<ZoneVectorWrapper>)
                    .get_data_for_skippable_function::<ZoneConsumedPreparseData>(
                        Ptr::new(p1),
                        p2,
                        Ptr::new(p3),
                        Ptr::new(p4),
                        Ptr::new(p5),
                        Ptr::new(p6),
                        Ptr::new(p7),
                        Ptr::new(p8),
                    );
                p_.raw()
            },
            has_skippable_function_at: |p0, p1| unsafe {
                Ptr::new(p0 as *mut BaseConsumedPreparseData<ZoneVectorWrapper>)
                    .has_skippable_function_at::<ZoneConsumedPreparseData>(p1)
            },
            restore_scope_allocation_data: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut BaseConsumedPreparseData<ZoneVectorWrapper>)
                    .restore_scope_allocation_data::<ZoneConsumedPreparseData>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3))
            },
            get_scope_data: |p0| unsafe { (*p0).get_scope_data() },
            get_child_data: |p0, p1, p2| unsafe {
                let p_ = (*p0).get_child_data(Ptr::new(p1), p2);
                p_.raw()
            },
        },
    },));
