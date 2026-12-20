// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/preparse-data-impl.h

use crate::experimental::redline::fast::scope::New;
use crate::lib::memory::{UniquePtrByteData, UniquePtrByteData_2, default_delete, unique_ptr};
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::ast::scopes::DeclarationScope;
use crate::src::common::globals::LanguageMode;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::Handle;
use crate::src::objects::shared_function_info::PreparseData;
use crate::src::objects::tagged::Tagged;
use crate::src::parsing::preparse_data::{
    ConsumedPreparseData, GetScopeData, PreparseDataBuilderByteData, ProducedPreparseData,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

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
    pub data: *mut ZoneVector<u8>,
}

impl ZoneVectorWrapperInner {
    #[inline]
    pub unsafe fn new() -> Self { Self { data: std::ptr::null_mut::<ZoneVector<u8>>() } }

    #[inline]
    pub unsafe fn with_data(data: *mut ZoneVector<u8>) -> Self { Self { data } }

    #[inline]
    pub unsafe fn data_length(self) -> i32 { ZoneVector::<u8>::size(self.data) as i32 }

    #[inline]
    pub unsafe fn get(self, index: i32) -> u8 { *ZoneVector::<u8>::at(self.data, index as usize) }
}

impl ZoneVectorWrapper {
    #[inline]
    pub unsafe fn new() -> Self { Self { inner: ZoneVectorWrapperInner::new() } }

    #[inline]
    pub unsafe fn with_data(data: *mut ZoneVector<u8>) -> Self {
        Self { inner: ZoneVectorWrapperInner::with_data(data) }
    }

    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *const ZoneVectorWrapperInner { &raw const (*this).inner }
}

impl New for ZoneVectorWrapper {
    #[inline(always)]
    unsafe fn new() -> Self { ZoneVectorWrapper::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseConsumedPreparseDataVtable<Data> {
    pub base: ConsumedPreparseData,
    pub scope_data:
        unique_ptr<BaseConsumedPreparseDataByteData<Data>, default_delete<BaseConsumedPreparseDataByteData<Data>>>,
    /// When consuming the data, these indexes point to the data we're going to
    /// consume next.
    pub child_index: i32,
}

impl BaseConsumedPreparseDataVtable<Tagged<PreparseData>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const BASE_CONSUMED_PREPARSE_DATA_PREPARSE_DATA_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrByteData::destroy_3(&raw mut (*this).scope_data);
        ConsumedPreparseData::destroy(this as *mut ConsumedPreparseData);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ConsumedPreparseData::new(),
            scope_data: UniquePtrByteData::with_p(rt::new_at(
                rt::operator_new(size_of::<BaseConsumedPreparseDataByteData<Tagged<PreparseData>>>())
                    as *mut BaseConsumedPreparseDataByteData<Tagged<PreparseData>>,
                BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::new(),
            )),
            child_index: 0,
        };
        this.base.vptr = &raw const BASE_CONSUMED_PREPARSE_DATA_PREPARSE_DATA_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl BaseConsumedPreparseDataVtable<ZoneVectorWrapper> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr =
            &raw const BASE_CONSUMED_PREPARSE_DATA_ZONE_VECTOR_WRAPPER_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrByteData_2::destroy_3(&raw mut (*this).scope_data);
        ConsumedPreparseData::destroy(this as *mut ConsumedPreparseData);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ConsumedPreparseData::new(),
            scope_data: UniquePtrByteData_2::with_p(rt::new_at(
                rt::operator_new(size_of::<BaseConsumedPreparseDataByteData<ZoneVectorWrapper>>())
                    as *mut BaseConsumedPreparseDataByteData<ZoneVectorWrapper>,
                BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::new(),
            )),
            child_index: 0,
        };
        this.base.vptr =
            &raw const BASE_CONSUMED_PREPARSE_DATA_ZONE_VECTOR_WRAPPER_VTABLE.0.0.slots as *const rt::Table;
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
    pub consumed_data: *mut BaseConsumedPreparseDataByteData<Data>,
}

impl<Data: Copy> ReadingScope<Data> {
    #[inline]
    pub unsafe fn with_consumed_data(consumed_data: *mut BaseConsumedPreparseDataByteData<Data>, data: Data) -> Self {
        let this = Self { consumed_data };
        (*consumed_data).data = data;
        this
    }

    #[inline]
    pub unsafe fn new<T: Copy>(parent: *mut BaseConsumedPreparseDataVtable<Data>) -> Self
    where
        T: GetScopeData<Data>,
    {
        Self::with_consumed_data(
            (*parent).scope_data.get(),
            <T as GetScopeData<Data>>::get_scope_data(parent as *mut T),
        )
    }
}

impl BaseConsumedPreparseDataByteData<Tagged<PreparseData>> {
    #[inline]
    pub unsafe fn remaining_bytes(self) -> usize {
        PreparseData::data_length(self.data.arrow()).wrapping_sub(self.index) as usize
    }

    #[inline]
    pub unsafe fn has_remaining_bytes(self, bytes: usize) -> bool {
        self.index <= PreparseData::data_length(self.data.arrow()) && bytes <= self.remaining_bytes()
    }

    #[inline]
    pub unsafe fn read_varint32(this: *mut Self) -> i32 {
        let mut value: i32 = 0;
        let mut has_another_byte = false;
        let mut shift: u32 = 0;
        loop {
            let byte = PreparseData::get((*this).data.arrow(), {
                let v = (*this).index;
                (*this).index = v.wrapping_add(1);
                v
            });
            value |= ((byte & 0x7F) as i32).wrapping_shl(shift);
            shift = shift.wrapping_add(7);
            has_another_byte = (byte & 0x80) != 0;
            if !has_another_byte {
                break;
            }
        }
        (*this).stored_quarters = 0;
        value
    }

    #[inline]
    pub unsafe fn read_uint8(this: *mut Self) -> u8 {
        // Check that there indeed is a byte following.
        (*this).stored_quarters = 0;
        PreparseData::get((*this).data.arrow(), {
            let v = (*this).index;
            (*this).index = v.wrapping_add(1);
            v
        })
    }

    #[inline]
    pub unsafe fn read_quarter(this: *mut Self) -> u8 {
        if (*this).stored_quarters == 0 {
            // Check that there indeed are quarters following.
            (*this).stored_byte = PreparseData::get((*this).data.arrow(), {
                let v = (*this).index;
                (*this).index = v.wrapping_add(1);
                v
            });
            (*this).stored_quarters = 4;
        }
        // Read the first 2 bits from stored_byte.
        let result = (((*this).stored_byte as i32 >> 6) & 3) as u8;
        (*this).stored_quarters = (*this).stored_quarters.wrapping_sub(1);
        (*this).stored_byte <<= 2;
        result
    }
}

impl BaseConsumedPreparseDataByteData<ZoneVectorWrapper> {
    #[inline]
    pub unsafe fn remaining_bytes(this: *const Self) -> usize {
        (*ZoneVectorWrapper::arrow(&raw const (*this).data)).data_length().wrapping_sub((*this).index) as usize
    }

    #[inline]
    pub unsafe fn has_remaining_bytes(this: *const Self, bytes: usize) -> bool {
        (*this).index <= (*ZoneVectorWrapper::arrow(&raw const (*this).data)).data_length()
            && bytes <= Self::remaining_bytes(this)
    }

    #[inline]
    pub unsafe fn read_varint32(this: *mut Self) -> i32 {
        let mut value: i32 = 0;
        let mut has_another_byte = false;
        let mut shift: u32 = 0;
        loop {
            let object = ZoneVectorWrapper::arrow(&raw const (*this).data);
            let v = (*this).index;
            (*this).index = v.wrapping_add(1);
            let byte = (*object).get(v);
            value |= ((byte & 0x7F) as i32).wrapping_shl(shift);
            shift = shift.wrapping_add(7);
            has_another_byte = (byte & 0x80) != 0;
            if !has_another_byte {
                break;
            }
        }
        (*this).stored_quarters = 0;
        value
    }

    #[inline]
    pub unsafe fn read_uint8(this: *mut Self) -> u8 {
        // Check that there indeed is a byte following.
        (*this).stored_quarters = 0;
        let object = ZoneVectorWrapper::arrow(&raw const (*this).data);
        let v = (*this).index;
        (*this).index = v.wrapping_add(1);
        (*object).get(v)
    }

    #[inline]
    pub unsafe fn read_quarter(this: *mut Self) -> u8 {
        if (*this).stored_quarters == 0 {
            // Check that there indeed are quarters following.
            let object = ZoneVectorWrapper::arrow(&raw const (*this).data);
            let v = (*this).index;
            (*this).index = v.wrapping_add(1);
            (*this).stored_byte = (*object).get(v);
            (*this).stored_quarters = 4;
        }
        // Read the first 2 bits from stored_byte.
        let result = (((*this).stored_byte as i32 >> 6) & 3) as u8;
        (*this).stored_quarters = (*this).stored_quarters.wrapping_sub(1);
        (*this).stored_byte <<= 2;
        result
    }
}

impl<Data: Copy> BaseConsumedPreparseDataByteData<Data> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        Data: New,
    {
        Self { data: <Data as New>::new(), index: 0, stored_quarters: 0, stored_byte: 0 }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseConsumedPreparseDataVtable_2<Data> {
    pub destroy: unsafe fn(*mut BaseConsumedPreparseDataVtable<Data>),
    pub delete: unsafe fn(*mut BaseConsumedPreparseDataVtable<Data>),
    pub get_data_for_skippable_function: unsafe fn(
        *mut BaseConsumedPreparseDataVtable<Data>,
        *mut Zone,
        i32,
        *mut i32,
        *mut i32,
        *mut i32,
        *mut i32,
        *mut bool,
        *mut LanguageMode,
    ) -> *mut ProducedPreparseData,
    pub restore_scope_allocation_data:
        unsafe fn(*mut BaseConsumedPreparseDataVtable<Data>, *mut DeclarationScope, *mut AstValueFactory, *mut Zone),
    pub get_scope_data: unsafe fn(*mut BaseConsumedPreparseDataVtable<Data>) -> Data,
    pub get_child_data:
        unsafe fn(*mut BaseConsumedPreparseDataVtable<Data>, *mut Zone, i32) -> *mut ProducedPreparseData,
}

pub static BASE_CONSUMED_PREPARSE_DATA_PREPARSE_DATA_VTABLE: rt::Const<(
    rt::VTable<BaseConsumedPreparseDataVtable_2<Tagged<PreparseData>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BaseConsumedPreparseDataVtable_2::<Tagged<PreparseData>> {
        destroy: BaseConsumedPreparseDataVtable::<Tagged<PreparseData>>::destroy,
        delete: |p0| unsafe {
            BaseConsumedPreparseDataVtable::<Tagged<PreparseData>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_data_for_skippable_function:
            BaseConsumedPreparseDataVtable::<Tagged<PreparseData>>::get_data_for_skippable_function,
        restore_scope_allocation_data:
            BaseConsumedPreparseDataVtable::<Tagged<PreparseData>>::restore_scope_allocation_data,
        get_scope_data: |p0| rt::pure_virtual(),
        get_child_data: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static BASE_CONSUMED_PREPARSE_DATA_ZONE_VECTOR_WRAPPER_VTABLE: rt::Const<(
    rt::VTable<BaseConsumedPreparseDataVtable_2<ZoneVectorWrapper>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BaseConsumedPreparseDataVtable_2::<ZoneVectorWrapper> {
        destroy: BaseConsumedPreparseDataVtable::<ZoneVectorWrapper>::destroy,
        delete: |p0| unsafe {
            BaseConsumedPreparseDataVtable::<ZoneVectorWrapper>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_data_for_skippable_function:
            BaseConsumedPreparseDataVtable::<ZoneVectorWrapper>::get_data_for_skippable_function,
        restore_scope_allocation_data:
            BaseConsumedPreparseDataVtable::<ZoneVectorWrapper>::restore_scope_allocation_data,
        get_scope_data: |p0| rt::pure_virtual(),
        get_child_data: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub trait ReadQuarter: Sized {
    unsafe fn read_quarter(this: *mut Self) -> u8;
}

impl ReadQuarter for BaseConsumedPreparseDataByteData<Tagged<PreparseData>> {
    #[inline(always)]
    unsafe fn read_quarter(this: *mut Self) -> u8 {
        BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_quarter(this)
    }
}

impl ReadQuarter for BaseConsumedPreparseDataByteData<ZoneVectorWrapper> {
    #[inline(always)]
    unsafe fn read_quarter(this: *mut Self) -> u8 {
        BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_quarter(this)
    }
}

/// Implementation of ConsumedPreparseData for on-heap data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnHeapConsumedPreparseData {
    pub base: BaseConsumedPreparseDataVtable<Tagged<PreparseData>>,
    pub isolate: *mut LocalIsolate,
    pub data: Handle<PreparseData>,
}

impl OnHeapConsumedPreparseData {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BaseConsumedPreparseDataVtable::<Tagged<PreparseData>>::destroy(
            this as *mut BaseConsumedPreparseDataVtable<Tagged<PreparseData>>,
        );
    }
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
    pub restore_scope_allocation_data:
        unsafe fn(*mut OnHeapConsumedPreparseData, *mut DeclarationScope, *mut AstValueFactory, *mut Zone),
    pub get_scope_data: unsafe fn(*mut OnHeapConsumedPreparseData) -> Tagged<PreparseData>,
    pub get_child_data: unsafe fn(*mut OnHeapConsumedPreparseData, *mut Zone, i32) -> *mut ProducedPreparseData,
}

pub static ON_HEAP_CONSUMED_PREPARSE_DATA_VTABLE: rt::Const<(rt::VTable<OnHeapConsumedPreparseDataVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OnHeapConsumedPreparseDataVtable {
            destroy: OnHeapConsumedPreparseData::destroy,
            delete: |p0| unsafe {
                OnHeapConsumedPreparseData::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_data_for_skippable_function: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                BaseConsumedPreparseDataVtable::<Tagged<PreparseData>>::get_data_for_skippable_function(
                    p0 as *mut BaseConsumedPreparseDataVtable<Tagged<PreparseData>>,
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                    p6,
                    p7,
                    p8,
                )
            },
            restore_scope_allocation_data: |p0, p1, p2, p3| unsafe {
                BaseConsumedPreparseDataVtable::<Tagged<PreparseData>>::restore_scope_allocation_data(
                    p0 as *mut BaseConsumedPreparseDataVtable<Tagged<PreparseData>>,
                    p1,
                    p2,
                    p3,
                )
            },
            get_scope_data: OnHeapConsumedPreparseData::get_scope_data,
            get_child_data: OnHeapConsumedPreparseData::get_child_data,
        },
    },));

/// A serialized PreparseData in zone memory (as apposed to being on-heap).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZonePreparseData {
    pub byte_data: ZoneVector<u8>,
    pub children: ZoneVector<*mut ZonePreparseData>,
}

impl ZonePreparseData {
    #[inline]
    pub unsafe fn children_length(this: *const Self) -> i32 {
        ZoneVector::<*mut Self>::size(&raw const (*this).children) as i32
    }

    #[inline]
    pub unsafe fn get_child(this: *mut Self, index: i32) -> *mut Self {
        *ZoneVector::<*mut Self>::index(&raw mut (*this).children, index as usize)
    }

    #[inline]
    pub unsafe fn set_child(this: *mut Self, index: i32, child: *mut Self) {
        *ZoneVector::<*mut Self>::index(&raw mut (*this).children, index as usize) = child;
    }

    #[inline]
    pub unsafe fn byte_data(this: *mut Self) -> *mut ZoneVector<u8> { &raw mut (*this).byte_data }
}

impl PreparseDataBuilderByteData {
    #[inline]
    pub unsafe fn copy_to_zone(this: *mut Self, zone: *mut Zone, children_length: i32) -> *mut ZonePreparseData {
        Zone::make_zone_preparse_data(zone, zone, &raw mut (*this).zone_byte_data, children_length)
    }
}

/// Implementation of ConsumedPreparseData for PreparseData
/// serialized into zone memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneConsumedPreparseData {
    pub base: BaseConsumedPreparseDataVtable<ZoneVectorWrapper>,
    pub data: *mut ZonePreparseData,
    pub scope_data_wrapper: ZoneVectorWrapper,
}

impl ZoneConsumedPreparseData {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BaseConsumedPreparseDataVtable::<ZoneVectorWrapper>::destroy(
            this as *mut BaseConsumedPreparseDataVtable<ZoneVectorWrapper>,
        );
    }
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
    pub restore_scope_allocation_data:
        unsafe fn(*mut ZoneConsumedPreparseData, *mut DeclarationScope, *mut AstValueFactory, *mut Zone),
    pub get_scope_data: unsafe fn(*mut ZoneConsumedPreparseData) -> ZoneVectorWrapper,
    pub get_child_data: unsafe fn(*mut ZoneConsumedPreparseData, *mut Zone, i32) -> *mut ProducedPreparseData,
}

pub static ZONE_CONSUMED_PREPARSE_DATA_VTABLE: rt::Const<(rt::VTable<ZoneConsumedPreparseDataVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ZoneConsumedPreparseDataVtable {
            destroy: ZoneConsumedPreparseData::destroy,
            delete: |p0| unsafe {
                ZoneConsumedPreparseData::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_data_for_skippable_function: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                BaseConsumedPreparseDataVtable::<ZoneVectorWrapper>::get_data_for_skippable_function(
                    p0 as *mut BaseConsumedPreparseDataVtable<ZoneVectorWrapper>,
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                    p6,
                    p7,
                    p8,
                )
            },
            restore_scope_allocation_data: |p0, p1, p2, p3| unsafe {
                BaseConsumedPreparseDataVtable::<ZoneVectorWrapper>::restore_scope_allocation_data(
                    p0 as *mut BaseConsumedPreparseDataVtable<ZoneVectorWrapper>,
                    p1,
                    p2,
                    p3,
                )
            },
            get_scope_data: ZoneConsumedPreparseData::get_scope_data,
            get_child_data: ZoneConsumedPreparseData::get_child_data,
        },
    },));
