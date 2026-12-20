// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/preparse-data-impl.h

use std::ptr;
use crate::include::v8_maybe::New;
use crate::lib::memory::{Delete, UniquePtrByteData, UniquePtrByteData_2, default_delete, unique_ptr};
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::ast::scopes::DeclarationScope;
use crate::src::common::globals::LanguageMode;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::Handle;
use crate::src::objects::shared_function_info::PreparseData;
use crate::src::objects::tagged::Tagged;
use crate::src::parsing::preparse_data::{
    ConsumedPreparseData, PreparseDataBuilderByteData, ProducedPreparseData, ReadQuarter,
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
    pub unsafe fn new() -> Self { Self { data: ptr::null_mut() } }

    #[inline]
    pub unsafe fn with_data(data: *mut ZoneVector<u8>) -> Self { Self { data } }

    #[inline]
    pub unsafe fn data_length(self) -> i32 { ZoneVector::size(self.data) as i32 }

    #[inline]
    pub unsafe fn get(self, index: i32) -> u8 { *ZoneVector::at_mut(self.data, index as usize) }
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
}

impl BaseConsumedPreparseData<Tagged<PreparseData>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(BASE_CONSUMED_PREPARSE_DATA_PREPARSE_DATA_VTABLE);
        UniquePtrByteData::destroy_3(&raw mut (*this).scope_data);
        ConsumedPreparseData::destroy(this as *mut ConsumedPreparseData);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ConsumedPreparseData::new(),
            scope_data: UniquePtrByteData::with_ptr(rt::new_at(
                rt::operator_new(size_of::<BaseConsumedPreparseDataByteData<Tagged<PreparseData>>>())
                    as *mut BaseConsumedPreparseDataByteData<Tagged<PreparseData>>,
                BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::new(),
            )),
            child_index: 0,
        };
        this.base.vptr = rt::table!(BASE_CONSUMED_PREPARSE_DATA_PREPARSE_DATA_VTABLE);
        this
    }
}

impl BaseConsumedPreparseData<ZoneVectorWrapper> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(BASE_CONSUMED_PREPARSE_DATA_ZONE_VECTOR_WRAPPER_VTABLE);
        UniquePtrByteData_2::destroy_3(&raw mut (*this).scope_data);
        ConsumedPreparseData::destroy(this as *mut ConsumedPreparseData);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ConsumedPreparseData::new(),
            scope_data: UniquePtrByteData_2::with_ptr(rt::new_at(
                rt::operator_new(size_of::<BaseConsumedPreparseDataByteData<ZoneVectorWrapper>>())
                    as *mut BaseConsumedPreparseDataByteData<ZoneVectorWrapper>,
                BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::new(),
            )),
            child_index: 0,
        };
        this.base.vptr = rt::table!(BASE_CONSUMED_PREPARSE_DATA_ZONE_VECTOR_WRAPPER_VTABLE);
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
    pub unsafe fn new<T: Copy>(parent: *mut BaseConsumedPreparseData<Data>) -> Self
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
    // DCHECK(has_data);
    // DCHECK_LE(index, data->data_length());
    pub unsafe fn remaining_bytes(self) -> usize {
        PreparseData::data_length(self.data.arrow()).wrapping_sub(self.index) as usize
    }

    #[inline]
    // DCHECK(has_data);
    pub unsafe fn has_remaining_bytes(self, bytes: usize) -> bool {
        self.index <= PreparseData::data_length(self.data.arrow()) && bytes <= self.remaining_bytes()
    }

    #[inline]
    pub unsafe fn read_varint32(this: *mut Self) -> i32 {
        // DCHECK(has_remaining_bytes(VARINT32_MIN_SIZE));
        // DCHECK_EQ(data->get(index++), VARINT32_MIN_SIZE);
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
        // DCHECK_EQ(data->get(index++), kVarint32EndMarker);
        (*this).stored_quarters = 0;
        value
    }

    #[inline]
    pub unsafe fn read_uint8(this: *mut Self) -> u8 {
        // DCHECK(has_data);
        // DCHECK(has_remaining_bytes(UINT8_SIZE));
        // Check that there indeed is a byte following.
        // DCHECK_EQ(data->get(index++), UINT8_SIZE);
        (*this).stored_quarters = 0;
        PreparseData::get((*this).data.arrow(), {
            let v = (*this).index;
            (*this).index = v.wrapping_add(1);
            v
        })
    }

    #[inline]
    pub unsafe fn read_quarter(this: *mut Self) -> u8 {
        // DCHECK(has_data);
        if (*this).stored_quarters == 0 {
            // DCHECK(has_remaining_bytes(UINT8_SIZE));
            // Check that there indeed are quarters following.
            // DCHECK_EQ(data->get(index++), kQuarterMarker);
            (*this).stored_byte = PreparseData::get((*this).data.arrow(), {
                let v = (*this).index;
                (*this).index = v.wrapping_add(1);
                v
            });
            (*this).stored_quarters = 4;
        }
        // Read the first 2 bits from stored_byte.
        let result = (((*this).stored_byte as i32 >> 6) & 3) as u8;
        // DCHECK_LE(result, 3);
        (*this).stored_quarters = (*this).stored_quarters.wrapping_sub(1);
        (*this).stored_byte <<= 2;
        result
    }
}

impl BaseConsumedPreparseDataByteData<ZoneVectorWrapper> {
    #[inline]
    // DCHECK(has_data);
    // DCHECK_LE(index, data->data_length());
    pub unsafe fn remaining_bytes(this: *const Self) -> usize {
        (*ZoneVectorWrapper::arrow(&raw const (*this).data)).data_length().wrapping_sub((*this).index) as usize
    }

    #[inline]
    // DCHECK(has_data);
    pub unsafe fn has_remaining_bytes(this: *const Self, bytes: usize) -> bool {
        (*this).index <= (*ZoneVectorWrapper::arrow(&raw const (*this).data)).data_length()
            && bytes <= Self::remaining_bytes(this)
    }

    #[inline]
    pub unsafe fn read_varint32(this: *mut Self) -> i32 {
        // DCHECK(has_remaining_bytes(VARINT32_MIN_SIZE));
        // DCHECK_EQ(data->get(index++), VARINT32_MIN_SIZE);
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
        // DCHECK_EQ(data->get(index++), kVarint32EndMarker);
        (*this).stored_quarters = 0;
        value
    }

    #[inline]
    pub unsafe fn read_uint8(this: *mut Self) -> u8 {
        // DCHECK(has_data);
        // DCHECK(has_remaining_bytes(UINT8_SIZE));
        // Check that there indeed is a byte following.
        // DCHECK_EQ(data->get(index++), UINT8_SIZE);
        (*this).stored_quarters = 0;
        let object = ZoneVectorWrapper::arrow(&raw const (*this).data);
        let v = (*this).index;
        (*this).index = v.wrapping_add(1);
        (*object).get(v)
    }

    #[inline]
    pub unsafe fn read_quarter(this: *mut Self) -> u8 {
        // DCHECK(has_data);
        if (*this).stored_quarters == 0 {
            // DCHECK(has_remaining_bytes(UINT8_SIZE));
            // Check that there indeed are quarters following.
            // DCHECK_EQ(data->get(index++), kQuarterMarker);
            let object = ZoneVectorWrapper::arrow(&raw const (*this).data);
            let v = (*this).index;
            (*this).index = v.wrapping_add(1);
            (*this).stored_byte = (*object).get(v);
            (*this).stored_quarters = 4;
        }
        // Read the first 2 bits from stored_byte.
        let result = (((*this).stored_byte as i32 >> 6) & 3) as u8;
        // DCHECK_LE(result, 3);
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
        destroy: BaseConsumedPreparseData::<Tagged<PreparseData>>::destroy,
        delete: |p0| unsafe {
            BaseConsumedPreparseData::<Tagged<PreparseData>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_data_for_skippable_function:
            BaseConsumedPreparseData::<Tagged<PreparseData>>::get_data_for_skippable_function,
        restore_scope_allocation_data: BaseConsumedPreparseData::<Tagged<PreparseData>>::restore_scope_allocation_data,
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
        destroy: BaseConsumedPreparseData::<ZoneVectorWrapper>::destroy,
        delete: |p0| unsafe {
            BaseConsumedPreparseData::<ZoneVectorWrapper>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_data_for_skippable_function: BaseConsumedPreparseData::<ZoneVectorWrapper>::get_data_for_skippable_function,
        restore_scope_allocation_data: BaseConsumedPreparseData::<ZoneVectorWrapper>::restore_scope_allocation_data,
        get_scope_data: |p0| rt::pure_virtual(),
        get_child_data: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub trait GetScopeData<T>: Sized {
    unsafe fn get_scope_data(this: *mut Self) -> T;
}

rt::forward!(BaseConsumedPreparseDataByteData<Tagged<PreparseData>> as ReadQuarter: read_quarter(this: *mut Self) -> u8 = Self::read_quarter);
rt::forward!(BaseConsumedPreparseDataByteData<ZoneVectorWrapper> as ReadQuarter: read_quarter(this: *mut Self) -> u8 = Self::read_quarter);

/// Implementation of ConsumedPreparseData for on-heap data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnHeapConsumedPreparseData {
    pub base: BaseConsumedPreparseData<Tagged<PreparseData>>,
    pub isolate: *mut LocalIsolate,
    pub data: Handle<PreparseData>,
}

impl OnHeapConsumedPreparseData {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const OnHeapConsumedPreparseDataVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BaseConsumedPreparseData::<Tagged<PreparseData>>::destroy(
            this as *mut BaseConsumedPreparseData<Tagged<PreparseData>>,
        );
    }
}

rt::forward!(OnHeapConsumedPreparseData as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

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
        type_info: ptr::null(),
        slots: OnHeapConsumedPreparseDataVtable {
            destroy: OnHeapConsumedPreparseData::destroy,
            delete: |p0| unsafe {
                OnHeapConsumedPreparseData::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_data_for_skippable_function: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                BaseConsumedPreparseData::<Tagged<PreparseData>>::get_data_for_skippable_function(
                    p0 as *mut BaseConsumedPreparseData<Tagged<PreparseData>>,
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
                BaseConsumedPreparseData::<Tagged<PreparseData>>::restore_scope_allocation_data(
                    p0 as *mut BaseConsumedPreparseData<Tagged<PreparseData>>,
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
    pub unsafe fn children_length(this: *const Self) -> i32 { ZoneVector::size(&raw const (*this).children) as i32 }

    #[inline]
    pub unsafe fn get_child(this: *mut Self, index: i32) -> *mut Self {
        *ZoneVector::index_mut(&raw mut (*this).children, index as usize)
    }

    #[inline]
    pub unsafe fn set_child(this: *mut Self, index: i32, child: *mut Self) {
        rt::dcheck!(!child.is_null());
        *ZoneVector::index_mut(&raw mut (*this).children, index as usize) = child;
    }

    #[inline]
    pub unsafe fn byte_data(this: *mut Self) -> *mut ZoneVector<u8> { &raw mut (*this).byte_data }
}

impl PreparseDataBuilderByteData {
    #[inline]
    // DCHECK(is_finalized);
    pub unsafe fn copy_to_zone(this: *mut Self, zone: *mut Zone, children_length: i32) -> *mut ZonePreparseData {
        Zone::make_zone_preparse_data(zone, zone, &raw mut (*this).zone_byte_data, children_length)
    }
}

/// Implementation of ConsumedPreparseData for PreparseData
/// serialized into zone memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneConsumedPreparseData {
    pub base: BaseConsumedPreparseData<ZoneVectorWrapper>,
    pub data: *mut ZonePreparseData,
    pub scope_data_wrapper: ZoneVectorWrapper,
}

impl ZoneConsumedPreparseData {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ZoneConsumedPreparseDataVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BaseConsumedPreparseData::<ZoneVectorWrapper>::destroy(
            this as *mut BaseConsumedPreparseData<ZoneVectorWrapper>,
        );
    }
}

rt::forward!(ZoneConsumedPreparseData as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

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
        type_info: ptr::null(),
        slots: ZoneConsumedPreparseDataVtable {
            destroy: ZoneConsumedPreparseData::destroy,
            delete: |p0| unsafe {
                ZoneConsumedPreparseData::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_data_for_skippable_function: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                BaseConsumedPreparseData::<ZoneVectorWrapper>::get_data_for_skippable_function(
                    p0 as *mut BaseConsumedPreparseData<ZoneVectorWrapper>,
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
                BaseConsumedPreparseData::<ZoneVectorWrapper>::restore_scope_allocation_data(
                    p0 as *mut BaseConsumedPreparseData<ZoneVectorWrapper>,
                    p1,
                    p2,
                    p3,
                )
            },
            get_scope_data: ZoneConsumedPreparseData::get_scope_data,
            get_child_data: ZoneConsumedPreparseData::get_child_data,
        },
    },));
