// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/preparse-data-impl.h

use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::ast::scopes::DeclarationScope;
use crate::src::common::globals::LanguageMode;
use crate::src::copies::lib::__memory::unique_ptr::{__Cr_unique_ptr_ByteData_512b4, __Cr_unique_ptr_ByteData_b00d7};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::Handle_PreparseData;
use crate::src::objects::shared_function_info::PreparseData;
use crate::src::objects::tagged::Tagged_PreparseData;
use crate::src::parsing::preparse_data::{ConsumedPreparseData, PreparseDataBuilder_ByteData, ProducedPreparseData};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneVector_ZonePreparseData_ptr, ZoneVector_u8};

// Wraps a ZoneVector<uint8_t> to have with functions named the same as
// Tagged<PodArray<uint8_t>>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorWrapper {
    pub inner_: ZoneVectorWrapper_Inner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorWrapper_Inner {
    pub data_: *mut ZoneVector_u8,
}

impl ZoneVectorWrapper_Inner {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ZoneVector_u8>() } }

    #[inline]
    pub unsafe fn new_ZoneVector_u8_ptr(data: *mut ZoneVector_u8) -> Self { Self { data_: data } }

    #[inline]
    pub unsafe fn data_length(self) -> i32 { ZoneVector_u8::size(self.data_) as i32 }

    #[inline]
    pub unsafe fn get(self, index: i32) -> u8 { *ZoneVector_u8::at(self.data_, index as usize) }
}

impl ZoneVectorWrapper {
    #[inline]
    pub unsafe fn new() -> Self { Self { inner_: ZoneVectorWrapper_Inner::new() } }

    #[inline]
    pub unsafe fn new_ZoneVector_u8_ptr(data: *mut ZoneVector_u8) -> Self {
        Self { inner_: ZoneVectorWrapper_Inner::new_ZoneVector_u8_ptr(data) }
    }

    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const ZoneVectorWrapper_Inner { &raw const (*this).inner_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseConsumedPreparseData_Tagged_PreparseData {
    pub base: ConsumedPreparseData,
    pub scope_data_: __Cr_unique_ptr_ByteData_512b4,
    // When consuming the data, these indexes point to the data we're going to
    // consume next.
    pub child_index_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseConsumedPreparseData_Tagged_PreparseData_vtable {
    pub destroy: unsafe fn(*mut BaseConsumedPreparseData_Tagged_PreparseData),
    pub delete: unsafe fn(*mut BaseConsumedPreparseData_Tagged_PreparseData),
    pub GetDataForSkippableFunction: unsafe fn(
        *mut BaseConsumedPreparseData_Tagged_PreparseData,
        *mut Zone,
        i32,
        *mut i32,
        *mut i32,
        *mut i32,
        *mut i32,
        *mut bool,
        *mut LanguageMode,
    ) -> *mut ProducedPreparseData,
    pub RestoreScopeAllocationData: unsafe fn(
        *mut BaseConsumedPreparseData_Tagged_PreparseData,
        *mut DeclarationScope,
        *mut AstValueFactory,
        *mut Zone,
    ),
    pub GetScopeData: unsafe fn(*mut BaseConsumedPreparseData_Tagged_PreparseData) -> Tagged_PreparseData,
    pub GetChildData:
        unsafe fn(*mut BaseConsumedPreparseData_Tagged_PreparseData, *mut Zone, i32) -> *mut ProducedPreparseData,
}

pub static BaseConsumedPreparseData_Tagged_PreparseData_VTABLE: rt::Const<(
    rt::VTable<BaseConsumedPreparseData_Tagged_PreparseData_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BaseConsumedPreparseData_Tagged_PreparseData_vtable {
        destroy: BaseConsumedPreparseData_Tagged_PreparseData::dtor,
        delete: |p0| unsafe {
            BaseConsumedPreparseData_Tagged_PreparseData::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetDataForSkippableFunction: BaseConsumedPreparseData_Tagged_PreparseData::GetDataForSkippableFunction,
        RestoreScopeAllocationData: BaseConsumedPreparseData_Tagged_PreparseData::RestoreScopeAllocationData,
        GetScopeData: |p0| rt::pure_virtual(),
        GetChildData: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl BaseConsumedPreparseData_Tagged_PreparseData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr =
            &raw const BaseConsumedPreparseData_Tagged_PreparseData_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_ByteData_512b4::dtor(&raw mut (*this).scope_data_);
        ConsumedPreparseData::dtor(this as *mut ConsumedPreparseData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseConsumedPreparseData_ZoneVectorWrapper {
    pub base: ConsumedPreparseData,
    pub scope_data_: __Cr_unique_ptr_ByteData_b00d7,
    // When consuming the data, these indexes point to the data we're going to
    // consume next.
    pub child_index_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseConsumedPreparseData_ZoneVectorWrapper_vtable {
    pub destroy: unsafe fn(*mut BaseConsumedPreparseData_ZoneVectorWrapper),
    pub delete: unsafe fn(*mut BaseConsumedPreparseData_ZoneVectorWrapper),
    pub GetDataForSkippableFunction: unsafe fn(
        *mut BaseConsumedPreparseData_ZoneVectorWrapper,
        *mut Zone,
        i32,
        *mut i32,
        *mut i32,
        *mut i32,
        *mut i32,
        *mut bool,
        *mut LanguageMode,
    ) -> *mut ProducedPreparseData,
    pub RestoreScopeAllocationData: unsafe fn(
        *mut BaseConsumedPreparseData_ZoneVectorWrapper,
        *mut DeclarationScope,
        *mut AstValueFactory,
        *mut Zone,
    ),
    pub GetScopeData: unsafe fn(*mut BaseConsumedPreparseData_ZoneVectorWrapper) -> ZoneVectorWrapper,
    pub GetChildData:
        unsafe fn(*mut BaseConsumedPreparseData_ZoneVectorWrapper, *mut Zone, i32) -> *mut ProducedPreparseData,
}

pub static BaseConsumedPreparseData_ZoneVectorWrapper_VTABLE: rt::Const<(
    rt::VTable<BaseConsumedPreparseData_ZoneVectorWrapper_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BaseConsumedPreparseData_ZoneVectorWrapper_vtable {
        destroy: BaseConsumedPreparseData_ZoneVectorWrapper::dtor,
        delete: |p0| unsafe {
            BaseConsumedPreparseData_ZoneVectorWrapper::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetDataForSkippableFunction: BaseConsumedPreparseData_ZoneVectorWrapper::GetDataForSkippableFunction,
        RestoreScopeAllocationData: BaseConsumedPreparseData_ZoneVectorWrapper::RestoreScopeAllocationData,
        GetScopeData: |p0| rt::pure_virtual(),
        GetChildData: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl BaseConsumedPreparseData_ZoneVectorWrapper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const BaseConsumedPreparseData_ZoneVectorWrapper_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_ByteData_b00d7::dtor(&raw mut (*this).scope_data_);
        ConsumedPreparseData::dtor(this as *mut ConsumedPreparseData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseConsumedPreparseData_Tagged_PreparseData_ByteData {
    pub data_: Tagged_PreparseData,
    pub index_: i32,
    pub stored_quarters_: u8,
    pub stored_byte_: u8,
}

impl BaseConsumedPreparseData_Tagged_PreparseData_ByteData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { data_: Tagged_PreparseData::new(), index_: 0, stored_quarters_: 0, stored_byte_: 0 }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseConsumedPreparseData_ZoneVectorWrapper_ByteData {
    pub data_: ZoneVectorWrapper,
    pub index_: i32,
    pub stored_quarters_: u8,
    pub stored_byte_: u8,
}

impl BaseConsumedPreparseData_ZoneVectorWrapper_ByteData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { data_: ZoneVectorWrapper::new(), index_: 0, stored_quarters_: 0, stored_byte_: 0 }
    }
}

// Reading from the ByteData is only allowed when a ReadingScope is on the
// stack. This ensures that we have a DisallowGarbageCollection in place
// whenever ByteData holds a raw pointer into the heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseConsumedPreparseData_Tagged_PreparseData_ByteData_ReadingScope {
    pub consumed_data_: *mut BaseConsumedPreparseData_Tagged_PreparseData_ByteData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseConsumedPreparseData_ZoneVectorWrapper_ByteData_ReadingScope {
    pub consumed_data_: *mut BaseConsumedPreparseData_ZoneVectorWrapper_ByteData,
}

impl BaseConsumedPreparseData_Tagged_PreparseData_ByteData_ReadingScope {
    #[inline]
    pub unsafe fn new_ByteData_ptr(
        consumed_data: *mut BaseConsumedPreparseData_Tagged_PreparseData_ByteData,
        data: Tagged_PreparseData,
    ) -> Self {
        let this = Self { consumed_data_: consumed_data };
        (*consumed_data).data_ = data;
        this
    }
}

impl BaseConsumedPreparseData_ZoneVectorWrapper_ByteData_ReadingScope {
    #[inline]
    pub unsafe fn new_ByteData_ptr(
        consumed_data: *mut BaseConsumedPreparseData_ZoneVectorWrapper_ByteData,
        data: ZoneVectorWrapper,
    ) -> Self {
        let this = Self { consumed_data_: consumed_data };
        (*consumed_data).data_ = data;
        this
    }
}

impl BaseConsumedPreparseData_Tagged_PreparseData_ByteData_ReadingScope {
    #[inline]
    pub unsafe fn new(parent: *mut BaseConsumedPreparseData_Tagged_PreparseData) -> Self {
        Self::new_ByteData_ptr(
            (*parent).scope_data_.get(),
            OnHeapConsumedPreparseData::GetScopeData(parent as *mut OnHeapConsumedPreparseData),
        )
    }
}

impl BaseConsumedPreparseData_ZoneVectorWrapper_ByteData_ReadingScope {
    #[inline]
    pub unsafe fn new(parent: *mut BaseConsumedPreparseData_ZoneVectorWrapper) -> Self {
        Self::new_ByteData_ptr(
            (*parent).scope_data_.get(),
            ZoneConsumedPreparseData::GetScopeData(parent as *mut ZoneConsumedPreparseData),
        )
    }
}

impl BaseConsumedPreparseData_Tagged_PreparseData_ByteData {
    #[inline]
    pub unsafe fn RemainingBytes(self) -> usize {
        PreparseData::data_length(self.data_.op_arrow()).wrapping_sub(self.index_) as usize
    }
}

impl BaseConsumedPreparseData_ZoneVectorWrapper_ByteData {
    #[inline]
    pub unsafe fn RemainingBytes(this: *const Self) -> usize {
        (*ZoneVectorWrapper::op_arrow(&raw const (*this).data_)).data_length().wrapping_sub((*this).index_) as usize
    }
}

impl BaseConsumedPreparseData_Tagged_PreparseData_ByteData {
    #[inline]
    pub unsafe fn HasRemainingBytes(self, bytes: usize) -> bool {
        self.index_ <= PreparseData::data_length(self.data_.op_arrow()) && bytes <= self.RemainingBytes()
    }
}

impl BaseConsumedPreparseData_ZoneVectorWrapper_ByteData {
    #[inline]
    pub unsafe fn HasRemainingBytes(this: *const Self, bytes: usize) -> bool {
        (*this).index_ <= (*ZoneVectorWrapper::op_arrow(&raw const (*this).data_)).data_length()
            && bytes <= Self::RemainingBytes(this)
    }
}

impl BaseConsumedPreparseData_Tagged_PreparseData_ByteData {
    #[inline]
    pub unsafe fn ReadVarint32(this: *mut Self) -> i32 {
        let mut value: i32 = 0;
        let mut has_another_byte = false;
        let mut shift: u32 = 0;
        loop {
            let byte = PreparseData::get((*this).data_.op_arrow(), {
                let v_1 = (*this).index_;
                (*this).index_ = v_1.wrapping_add(1);
                v_1
            });
            value |= ((byte & 0x7F) as i32).wrapping_shl(shift);
            shift = shift.wrapping_add(7);
            has_another_byte = (byte & 0x80) != 0;
            if !has_another_byte {
                break;
            }
        }
        (*this).stored_quarters_ = 0;
        value
    }
}

impl BaseConsumedPreparseData_ZoneVectorWrapper_ByteData {
    #[inline]
    pub unsafe fn ReadVarint32(this: *mut Self) -> i32 {
        let mut value: i32 = 0;
        let mut has_another_byte = false;
        let mut shift: u32 = 0;
        loop {
            let this_1 = ZoneVectorWrapper::op_arrow(&raw const (*this).data_);
            let v_2 = (*this).index_;
            (*this).index_ = v_2.wrapping_add(1);
            let byte: u8 = (*this_1).get(v_2);
            value |= ((byte & 0x7F) as i32).wrapping_shl(shift);
            shift = shift.wrapping_add(7);
            has_another_byte = (byte & 0x80) != 0;
            if !has_another_byte {
                break;
            }
        }
        (*this).stored_quarters_ = 0;
        value
    }
}

impl BaseConsumedPreparseData_Tagged_PreparseData_ByteData {
    #[inline]
    pub unsafe fn ReadUint8(this: *mut Self) -> u8 {
        (*this).stored_quarters_ = 0;
        PreparseData::get((*this).data_.op_arrow(), {
            let v_1 = (*this).index_;
            (*this).index_ = v_1.wrapping_add(1);
            v_1
        })
    }
}

impl BaseConsumedPreparseData_ZoneVectorWrapper_ByteData {
    #[inline]
    pub unsafe fn ReadUint8(this: *mut Self) -> u8 {
        (*this).stored_quarters_ = 0;
        let this_1 = ZoneVectorWrapper::op_arrow(&raw const (*this).data_);
        let v_2 = (*this).index_;
        (*this).index_ = v_2.wrapping_add(1);
        (*this_1).get(v_2)
    }
}

impl BaseConsumedPreparseData_Tagged_PreparseData_ByteData {
    #[inline]
    pub unsafe fn ReadQuarter(this: *mut Self) -> u8 {
        if (*this).stored_quarters_ == 0 {
            (*this).stored_byte_ = PreparseData::get((*this).data_.op_arrow(), {
                let v_1 = (*this).index_;
                (*this).index_ = v_1.wrapping_add(1);
                v_1
            });
            (*this).stored_quarters_ = 4;
        }
        // Read the first 2 bits from stored_byte_.
        let result = (((*this).stored_byte_ as i32 >> 6) & 3) as u8;
        (*this).stored_quarters_ = (*this).stored_quarters_.wrapping_sub(1);
        (*this).stored_byte_ <<= 2;
        result
    }
}

impl BaseConsumedPreparseData_ZoneVectorWrapper_ByteData {
    #[inline]
    pub unsafe fn ReadQuarter(this: *mut Self) -> u8 {
        if (*this).stored_quarters_ == 0 {
            let this_1 = ZoneVectorWrapper::op_arrow(&raw const (*this).data_);
            let v_2 = (*this).index_;
            (*this).index_ = v_2.wrapping_add(1);
            (*this).stored_byte_ = (*this_1).get(v_2);
            (*this).stored_quarters_ = 4;
        }
        // Read the first 2 bits from stored_byte_.
        let result = (((*this).stored_byte_ as i32 >> 6) & 3) as u8;
        (*this).stored_quarters_ = (*this).stored_quarters_.wrapping_sub(1);
        (*this).stored_byte_ <<= 2;
        result
    }
}

impl BaseConsumedPreparseData_Tagged_PreparseData {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ConsumedPreparseData::new(),
            scope_data_: __Cr_unique_ptr_ByteData_512b4::new_default_delete_ByteData_0(rt::new_at(
                rt::operator_new(size_of::<BaseConsumedPreparseData_Tagged_PreparseData_ByteData>())
                    as *mut BaseConsumedPreparseData_Tagged_PreparseData_ByteData,
                BaseConsumedPreparseData_Tagged_PreparseData_ByteData::new(),
            )),
            child_index_: 0,
        };
        this.base.vptr = &raw const BaseConsumedPreparseData_Tagged_PreparseData_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl BaseConsumedPreparseData_ZoneVectorWrapper {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ConsumedPreparseData::new(),
            scope_data_: __Cr_unique_ptr_ByteData_b00d7::new_default_delete_ByteData_0(rt::new_at(
                rt::operator_new(size_of::<BaseConsumedPreparseData_ZoneVectorWrapper_ByteData>())
                    as *mut BaseConsumedPreparseData_ZoneVectorWrapper_ByteData,
                BaseConsumedPreparseData_ZoneVectorWrapper_ByteData::new(),
            )),
            child_index_: 0,
        };
        this.base.vptr = &raw const BaseConsumedPreparseData_ZoneVectorWrapper_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

// Implementation of ConsumedPreparseData for on-heap data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnHeapConsumedPreparseData {
    pub base: BaseConsumedPreparseData_Tagged_PreparseData,
    pub isolate_: *mut LocalIsolate,
    pub data_: Handle_PreparseData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnHeapConsumedPreparseData_vtable {
    pub destroy: unsafe fn(*mut OnHeapConsumedPreparseData),
    pub delete: unsafe fn(*mut OnHeapConsumedPreparseData),
    pub GetDataForSkippableFunction: unsafe fn(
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
    pub RestoreScopeAllocationData:
        unsafe fn(*mut OnHeapConsumedPreparseData, *mut DeclarationScope, *mut AstValueFactory, *mut Zone),
    pub GetScopeData: unsafe fn(*mut OnHeapConsumedPreparseData) -> Tagged_PreparseData,
    pub GetChildData: unsafe fn(*mut OnHeapConsumedPreparseData, *mut Zone, i32) -> *mut ProducedPreparseData,
}

pub static OnHeapConsumedPreparseData_VTABLE: rt::Const<(rt::VTable<OnHeapConsumedPreparseData_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OnHeapConsumedPreparseData_vtable {
            destroy: OnHeapConsumedPreparseData::dtor,
            delete: |p0| unsafe {
                OnHeapConsumedPreparseData::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetDataForSkippableFunction: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                BaseConsumedPreparseData_Tagged_PreparseData::GetDataForSkippableFunction(
                    p0 as *mut BaseConsumedPreparseData_Tagged_PreparseData,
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
            RestoreScopeAllocationData: |p0, p1, p2, p3| unsafe {
                BaseConsumedPreparseData_Tagged_PreparseData::RestoreScopeAllocationData(
                    p0 as *mut BaseConsumedPreparseData_Tagged_PreparseData,
                    p1,
                    p2,
                    p3,
                )
            },
            GetScopeData: OnHeapConsumedPreparseData::GetScopeData,
            GetChildData: OnHeapConsumedPreparseData::GetChildData,
        },
    },));

impl OnHeapConsumedPreparseData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BaseConsumedPreparseData_Tagged_PreparseData::dtor(this as *mut BaseConsumedPreparseData_Tagged_PreparseData);
    }
}

// A serialized PreparseData in zone memory (as apposed to being on-heap).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZonePreparseData {
    pub byte_data_: ZoneVector_u8,
    pub children_: ZoneVector_ZonePreparseData_ptr,
}

impl ZonePreparseData {
    #[inline]
    pub unsafe fn children_length(this: *const Self) -> i32 {
        ZoneVector_ZonePreparseData_ptr::size(&raw const (*this).children_) as i32
    }

    #[inline]
    pub unsafe fn get_child(this: *mut Self, index: i32) -> *mut Self {
        *ZoneVector_ZonePreparseData_ptr::op_index(&raw mut (*this).children_, index as usize)
    }

    #[inline]
    pub unsafe fn set_child(this: *mut Self, index: i32, child: *mut Self) {
        *ZoneVector_ZonePreparseData_ptr::op_index(&raw mut (*this).children_, index as usize) = child;
    }

    #[inline]
    pub unsafe fn byte_data(this: *mut Self) -> *mut ZoneVector_u8 { &raw mut (*this).byte_data_ }
}

impl PreparseDataBuilder_ByteData {
    #[inline]
    pub unsafe fn CopyToZone(this: *mut Self, mut zone: *mut Zone, mut children_length: i32) -> *mut ZonePreparseData {
        Zone::New_ZonePreparseData_4949(
            zone,
            &raw mut zone,
            &mut &raw mut (*this).zone_byte_data_,
            &raw mut children_length,
        )
    }
}

// Implementation of ConsumedPreparseData for PreparseData
// serialized into zone memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneConsumedPreparseData {
    pub base: BaseConsumedPreparseData_ZoneVectorWrapper,
    pub data_: *mut ZonePreparseData,
    pub scope_data_wrapper_: ZoneVectorWrapper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneConsumedPreparseData_vtable {
    pub destroy: unsafe fn(*mut ZoneConsumedPreparseData),
    pub delete: unsafe fn(*mut ZoneConsumedPreparseData),
    pub GetDataForSkippableFunction: unsafe fn(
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
    pub RestoreScopeAllocationData:
        unsafe fn(*mut ZoneConsumedPreparseData, *mut DeclarationScope, *mut AstValueFactory, *mut Zone),
    pub GetScopeData: unsafe fn(*mut ZoneConsumedPreparseData) -> ZoneVectorWrapper,
    pub GetChildData: unsafe fn(*mut ZoneConsumedPreparseData, *mut Zone, i32) -> *mut ProducedPreparseData,
}

pub static ZoneConsumedPreparseData_VTABLE: rt::Const<(rt::VTable<ZoneConsumedPreparseData_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ZoneConsumedPreparseData_vtable {
            destroy: ZoneConsumedPreparseData::dtor,
            delete: |p0| unsafe {
                ZoneConsumedPreparseData::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetDataForSkippableFunction: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                BaseConsumedPreparseData_ZoneVectorWrapper::GetDataForSkippableFunction(
                    p0 as *mut BaseConsumedPreparseData_ZoneVectorWrapper,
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
            RestoreScopeAllocationData: |p0, p1, p2, p3| unsafe {
                BaseConsumedPreparseData_ZoneVectorWrapper::RestoreScopeAllocationData(
                    p0 as *mut BaseConsumedPreparseData_ZoneVectorWrapper,
                    p1,
                    p2,
                    p3,
                )
            },
            GetScopeData: ZoneConsumedPreparseData::GetScopeData,
            GetChildData: ZoneConsumedPreparseData::GetChildData,
        },
    },));

impl ZoneConsumedPreparseData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BaseConsumedPreparseData_ZoneVectorWrapper::dtor(this as *mut BaseConsumedPreparseData_ZoneVectorWrapper);
    }
}
