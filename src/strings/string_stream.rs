// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/string-stream.cc, src/strings/string-stream.h

use crate::imports::stdout;
use crate::lib::array::array;
use crate::lib::math::{isinf_f64, isnan_f64};
use crate::lib::memory::UniquePtrI8Array;
use crate::lib::span::span;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorHeapObjectHandleAllocator;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::{check_le_3, unreachable};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strings::sn_print_f;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::ConstVector;
use crate::src::common::globals::{AllocationType, HeapObjectReferenceType, WhereToStart};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, handle};
use crate::src::heap::factory::Factory;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::tagged_impl;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, PrimitiveArrayBase};
use crate::src::objects::heap_object::{
    HeapObject, is_byte_array_heap_object, is_fixed_array_heap_object, is_js_array_heap_object, is_js_object,
    is_js_object_heap_object, is_js_primitive_wrapper_heap_object, is_js_proxy, is_oddball, is_string, is_wasm_object,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{is_heap_object, is_number};
use crate::src::objects::objects::{Object, short_print, short_print_string_stream};
use crate::src::objects::oddball::Null;
use crate::src::objects::oddball_predicates::{
    is_any_hole, is_null_or_undefined, is_tdz_hole_object, is_the_hole_object, is_undefined_object,
};
use crate::src::objects::property_details::PropertyLocation;
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{String, StringCharacterStream};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedJSPrototype, TaggedObject, TaggedUnion};
use crate::src::objects::union::{Union, UnionHeapNumberBigInt};
use crate::src::utils::allocation::{delete_array, new_array};
use crate::src::utils::memcopy::mem_copy;
use crate::src::utils::utils::print_f_io_file;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringAllocator {
    pub vptr: *const rt::Table,
}

impl StringAllocator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const STRING_ALLOCATOR_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringAllocatorVtable {
    pub destroy: unsafe fn(*mut StringAllocator),
    pub delete: unsafe fn(*mut StringAllocator),
    pub allocate: unsafe fn(*mut StringAllocator, u32) -> *mut i8,
    pub grow: unsafe fn(*mut StringAllocator, *mut u32) -> *mut i8,
}

pub static STRING_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<StringAllocatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringAllocatorVtable {
        destroy: StringAllocator::destroy,
        delete: |p0| unsafe {
            StringAllocator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        allocate: |p0, p1| rt::pure_virtual(),
        grow: |p0, p1| rt::pure_virtual(),
    },
},));

/// Normal allocator uses new[] and delete[].
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStringAllocator {
    pub base: StringAllocator,
    pub space: *mut i8,
}

impl HeapStringAllocator {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: StringAllocator::new(), space: std::ptr::null_mut::<i8>() };
        this.base.vptr = &raw const HEAP_STRING_ALLOCATOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        delete_array::<i8>((*this).space);
        StringAllocator::destroy(this as *mut StringAllocator);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStringAllocatorVtable {
    pub destroy: unsafe fn(*mut HeapStringAllocator),
    pub delete: unsafe fn(*mut HeapStringAllocator),
    pub allocate: unsafe fn(*mut HeapStringAllocator, u32) -> *mut i8,
    pub grow: unsafe fn(*mut HeapStringAllocator, *mut u32) -> *mut i8,
}

impl rt::Destroy for HeapStringAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut HeapStringAllocator) { HeapStringAllocator::destroy(this) }
}

pub static HEAP_STRING_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<HeapStringAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapStringAllocatorVtable {
            destroy: HeapStringAllocator::destroy,
            delete: |p0| unsafe {
                HeapStringAllocator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            allocate: HeapStringAllocator::allocate,
            grow: HeapStringAllocator::grow,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedStringAllocator {
    pub base: StringAllocator,
    pub buffer: *mut i8,
    pub length: u32,
}

impl FixedStringAllocator {
    #[inline]
    pub unsafe fn new(buffer: *mut i8, length: u32) -> Self {
        let mut this = Self { base: StringAllocator::new(), buffer, length };
        this.base.vptr = &raw const FIXED_STRING_ALLOCATOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringAllocator::destroy(this as *mut StringAllocator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedStringAllocatorVtable {
    pub destroy: unsafe fn(*mut FixedStringAllocator),
    pub delete: unsafe fn(*mut FixedStringAllocator),
    pub allocate: unsafe fn(*mut FixedStringAllocator, u32) -> *mut i8,
    pub grow: unsafe fn(*mut FixedStringAllocator, *mut u32) -> *mut i8,
}

pub static FIXED_STRING_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<FixedStringAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixedStringAllocatorVtable {
            destroy: FixedStringAllocator::destroy,
            delete: |p0| unsafe {
                FixedStringAllocator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            allocate: FixedStringAllocator::allocate,
            grow: FixedStringAllocator::grow,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallStringOptimizedAllocator {
    pub base: StringAllocator,
    pub vector: *mut SmallVector<i8, 128>,
}

impl SmallStringOptimizedAllocator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringAllocator::destroy(this as *mut StringAllocator); }

    #[inline]
    pub unsafe fn new(vector: *mut SmallVector<i8, 128>) -> Self {
        let mut this = Self { base: StringAllocator::new(), vector };
        this.base.vptr = &raw const SMALL_STRING_OPTIMIZED_ALLOCATOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, bytes: u32) -> *mut i8 {
        <SmallVector<i8, 128>>::resize_3((*this).vector, bytes as usize);
        <SmallVector<i8, 128>>::data((*this).vector)
    }

    #[inline]
    pub unsafe fn grow(this: *mut Self, bytes: *mut u32) -> *mut i8 {
        let new_bytes = (*bytes).wrapping_mul(2);
        // Check for overflow.
        if new_bytes <= *bytes {
            return <SmallVector<i8, 128>>::data((*this).vector);
        }
        <SmallVector<i8, 128>>::resize_3((*this).vector, new_bytes as usize);
        *bytes = new_bytes;
        <SmallVector<i8, 128>>::data((*this).vector)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallStringOptimizedAllocatorVtable {
    pub destroy: unsafe fn(*mut SmallStringOptimizedAllocator),
    pub delete: unsafe fn(*mut SmallStringOptimizedAllocator),
    pub allocate: unsafe fn(*mut SmallStringOptimizedAllocator, u32) -> *mut i8,
    pub grow: unsafe fn(*mut SmallStringOptimizedAllocator, *mut u32) -> *mut i8,
}

pub static SMALL_STRING_OPTIMIZED_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<SmallStringOptimizedAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SmallStringOptimizedAllocatorVtable {
            destroy: SmallStringOptimizedAllocator::destroy,
            delete: |p0| unsafe {
                SmallStringOptimizedAllocator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            allocate: SmallStringOptimizedAllocator::allocate,
            grow: SmallStringOptimizedAllocator::grow,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringStream {
    pub allocator: *mut StringAllocator,
    pub object_print_mode: ObjectPrintMode,
    pub capacity: u32,
    /// does not include terminating 0-character
    pub length: u32,
    pub buffer: *mut i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FmtElm {
    pub data: FmtElmUnion,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FmtElmType {
    INT,
    DOUBLE,
    C_STR,
    LC_STR,
    OBJ,
    HANDLE,
    POINTER,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FmtElmUnion {
    pub u_double: f64,
}

impl FmtElmUnion {
    #[inline(always)]
    pub unsafe fn u_int(&self) -> *mut i32 { &raw const self.u_double as *mut i32 }

    #[inline(always)]
    pub unsafe fn u_c_str(&self) -> *mut *const i8 { &raw const self.u_double as *mut *const i8 }

    #[inline(always)]
    pub unsafe fn u_lc_str(&self) -> *mut *const ConstVector<u16> {
        &raw const self.u_double as *mut *const ConstVector<u16>
    }

    #[inline(always)]
    pub unsafe fn u_obj(&self) -> *mut usize { &raw const self.u_double as *mut usize }

    #[inline(always)]
    pub unsafe fn u_handle(&self) -> *mut *mut usize { &raw const self.u_double as *mut *mut usize }

    #[inline(always)]
    pub unsafe fn u_pointer(&self) -> *mut *mut rt::c_void { &raw const self.u_double as *mut *mut rt::c_void }
}

impl FmtElm {
    #[inline]
    pub unsafe fn new(value: i32) -> Self {
        let mut this = Self::from_fmt_elm_type(FmtElmType::INT);
        // NOLINT
        *this.data.u_int() = value;
        this
    }

    #[inline]
    pub unsafe fn from_str(value: *const i8) -> Self {
        let mut this = Self::from_fmt_elm_type(FmtElmType::C_STR);
        // NOLINT
        *this.data.u_c_str() = value;
        this
    }

    #[inline]
    pub unsafe fn from_tagged<T: Copy>(value: Tagged<T>) -> Self {
        let mut this = Self::from_fmt_elm_type(FmtElmType::OBJ);
        // NOLINT
        *this.data.u_obj() = value.base.base.ptr();
        this
    }

    #[inline]
    pub unsafe fn from_tagged_object(value: TaggedObject) -> Self {
        let mut this = Self::from_fmt_elm_type(FmtElmType::OBJ);
        // NOLINT
        *this.data.u_obj() = value.base.ptr();
        this
    }

    #[inline]
    pub unsafe fn from_tagged_js_any(value: TaggedUnion<UnionHeapNumberBigInt, TaggedObject>) -> Self {
        let mut this = Self::from_fmt_elm_type(FmtElmType::OBJ);
        // NOLINT
        *this.data.u_obj() = value.base.base.ptr();
        this
    }

    #[inline]
    pub unsafe fn from_void(value: *mut rt::c_void) -> Self {
        let mut this = Self::from_fmt_elm_type(FmtElmType::POINTER);
        // NOLINT
        *this.data.u_pointer() = value;
        this
    }

    #[inline]
    pub unsafe fn from_fmt_elm_type(p1: FmtElmType) -> Self { Self { data: rt::room!(FmtElmUnion) } }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ObjectPrintMode {
    PrintObjectConcise,
    PrintObjectVerbose,
}

impl StringStream {
    #[inline]
    pub unsafe fn new(allocator: *mut StringAllocator, object_print_mode: ObjectPrintMode) -> Self {
        let mut this = Self {
            allocator,
            object_print_mode,
            capacity: Self::INITIAL_CAPACITY as u32,
            length: 0,
            buffer: std::ptr::null_mut::<i8>(),
        };
        this.buffer = ((**(this.allocator as *const *const StringAllocatorVtable)).allocate)(
            this.allocator,
            Self::INITIAL_CAPACITY as u32,
        );
        *this.buffer.add(0) = 0;
        this
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, format: basic_string_view<i8, CharTraitsI8>) {
        Self::add_with_elms(this, format, span::<FmtElm, *const FmtElm>::new());
    }

    #[inline]
    pub unsafe fn add_with_args_str_i32(
        this: *mut Self,
        format: basic_string_view<i8, CharTraitsI8>,
        args: *const i8,
        args_3: *const i8,
        args_4: i32,
        args_5: i32,
        args_6: i32,
        args_7: i32,
        args_8: i32,
        args_9: i8,
        args_10: i32,
        args_11: i32,
        args_12: *const i8,
    ) {
        let elems: [FmtElm; 11] = [
            FmtElm::from_str(args),
            FmtElm::from_str(args_3),
            FmtElm::new(args_4),
            FmtElm::new(args_5),
            FmtElm::new(args_6),
            FmtElm::new(args_7),
            FmtElm::new(args_8),
            FmtElm::new(args_9 as i32),
            FmtElm::new(args_10),
            FmtElm::new(args_11),
            FmtElm::from_str(args_12),
        ];
        Self::add_with_elms(this, format, span::<FmtElm, *const FmtElm>::from_arr::<11>(&raw const elems));
    }

    #[inline]
    pub unsafe fn add_with_args_str_string_view(
        this: *mut Self,
        format: basic_string_view<i8, CharTraitsI8>,
        args: *const i8,
        args_3: *const i8,
        args_4: i32,
        args_5: i32,
    ) {
        let elems: [FmtElm; 4] =
            [FmtElm::from_str(args), FmtElm::from_str(args_3), FmtElm::new(args_4), FmtElm::new(args_5)];
        Self::add_with_elms(this, format, span::<FmtElm, *const FmtElm>::from_arr::<4>(&raw const elems));
    }

    #[inline]
    pub unsafe fn add_with_args_i32<Args0: Copy>(
        this: *mut Self,
        format: basic_string_view<i8, CharTraitsI8>,
        args: Args0,
        args_3: i32,
        args_4: Args0,
        args_5: i32,
        args_6: i32,
        args_7: i32,
        args_8: i32,
    ) where
        FmtElm: New<Args0>,
    {
        let elems: [FmtElm; 7] = [
            <FmtElm as New<Args0>>::new(args),
            FmtElm::new(args_3),
            <FmtElm as New<Args0>>::new(args_4),
            FmtElm::new(args_5),
            FmtElm::new(args_6),
            FmtElm::new(args_7),
            FmtElm::new(args_8),
        ];
        Self::add_with_elms(this, format, span::<FmtElm, *const FmtElm>::from_arr::<7>(&raw const elems));
    }

    #[inline]
    pub unsafe fn add_with_args_tagged<Args0: Copy, Args1: Copy, T: Copy>(
        this: *mut Self,
        format: basic_string_view<i8, CharTraitsI8>,
        args: Args0,
        args_3: Args1,
    ) where
        FmtElm: New<Args0> + New_2<Args1, T>,
    {
        let elems: [FmtElm; 2] = [<FmtElm as New<Args0>>::new(args), <FmtElm as New_2<Args1, T>>::new(args_3)];
        Self::add_with_elms(this, format, span::<FmtElm, *const FmtElm>::from_arr::<2>(&raw const elems));
    }

    #[inline]
    pub unsafe fn add_with_args<Args0: Copy>(this: *mut Self, format: basic_string_view<i8, CharTraitsI8>, args: Args0)
    where
        FmtElm: New<Args0>,
    {
        let elems: [FmtElm; 1] = [<FmtElm as New<Args0>>::new(args)];
        Self::add_with_elms(this, format, span::<FmtElm, *const FmtElm>::from_arr::<1>(&raw const elems));
    }

    #[inline]
    pub unsafe fn add_with_args_string_view_tagged<Args0: Copy, T: Copy>(
        this: *mut Self,
        format: basic_string_view<i8, CharTraitsI8>,
        args: Args0,
    ) where
        FmtElm: New_2<Args0, T>,
    {
        let elems: [FmtElm; 1] = [<FmtElm as New_2<Args0, T>>::new(args)];
        Self::add_with_elms(this, format, span::<FmtElm, *const FmtElm>::from_arr::<1>(&raw const elems));
    }

    #[inline]
    pub unsafe fn add_with_args_i8(
        this: *mut Self,
        format: basic_string_view<i8, CharTraitsI8>,
        args: i32,
        args_3: *mut i8,
        args_4: *mut rt::c_void,
        args_5: i32,
        args_6: i32,
        args_7: i32,
        args_8: *mut rt::c_void,
    ) {
        let elems: [FmtElm; 7] = [
            FmtElm::new(args),
            FmtElm::from_str(args_3),
            FmtElm::from_void(args_4),
            FmtElm::new(args_5),
            FmtElm::new(args_6),
            FmtElm::new(args_7),
            FmtElm::from_void(args_8),
        ];
        Self::add_with_elms(this, format, span::<FmtElm, *const FmtElm>::from_arr::<7>(&raw const elems));
    }

    #[inline]
    pub unsafe fn add_with_args_i32_i32(
        this: *mut Self,
        format: basic_string_view<i8, CharTraitsI8>,
        args: i32,
        args_3: i32,
        args_4: i32,
        args_5: i8,
        args_6: i32,
        args_7: i32,
        args_8: *const i8,
    ) {
        let elems: [FmtElm; 7] = [
            FmtElm::new(args),
            FmtElm::new(args_3),
            FmtElm::new(args_4),
            FmtElm::new(args_5 as i32),
            FmtElm::new(args_6),
            FmtElm::new(args_7),
            FmtElm::from_str(args_8),
        ];
        Self::add_with_elms(this, format, span::<FmtElm, *const FmtElm>::from_arr::<7>(&raw const elems));
    }

    #[inline]
    pub unsafe fn add_with_args_void_i32(
        this: *mut Self,
        format: basic_string_view<i8, CharTraitsI8>,
        args: i32,
        args_3: *mut rt::c_void,
        args_4: i32,
    ) {
        let elems: [FmtElm; 3] = [FmtElm::new(args), FmtElm::from_void(args_3), FmtElm::new(args_4)];
        Self::add_with_elms(this, format, span::<FmtElm, *const FmtElm>::from_arr::<3>(&raw const elems));
    }

    #[inline]
    pub unsafe fn add_with_args_void_string_view(
        this: *mut Self,
        format: basic_string_view<i8, CharTraitsI8>,
        args: i32,
        args_3: *mut rt::c_void,
    ) {
        let elems: [FmtElm; 2] = [FmtElm::new(args), FmtElm::from_void(args_3)];
        Self::add_with_elms(this, format, span::<FmtElm, *const FmtElm>::from_arr::<2>(&raw const elems));
    }

    #[inline]
    pub unsafe fn add_with_args_string_view_u8(this: *mut Self, format: basic_string_view<i8, CharTraitsI8>, args: u8) {
        let elems: [FmtElm; 1] = [FmtElm::new(args as i32)];
        Self::add_with_elms(this, format, span::<FmtElm, *const FmtElm>::from_arr::<1>(&raw const elems));
    }

    #[inline]
    pub unsafe fn add_with_args_u8(
        this: *mut Self,
        format: basic_string_view<i8, CharTraitsI8>,
        args: u32,
        args_3: u8,
        args_4: u8,
    ) {
        let elems: [FmtElm; 3] = [FmtElm::new(args as i32), FmtElm::new(args_3 as i32), FmtElm::new(args_4 as i32)];
        Self::add_with_elms(this, format, span::<FmtElm, *const FmtElm>::from_arr::<3>(&raw const elems));
    }

    #[inline]
    pub unsafe fn add_with_args_object(
        this: *mut Self,
        format: basic_string_view<i8, CharTraitsI8>,
        args: u32,
        args_3: TaggedObject,
    ) {
        let elems: [FmtElm; 2] = [FmtElm::new(args as i32), FmtElm::from_tagged_object(args_3)];
        Self::add_with_elms(this, format, span::<FmtElm, *const FmtElm>::from_arr::<2>(&raw const elems));
    }

    #[inline]
    pub unsafe fn add_with_args_string_view_u32(
        this: *mut Self,
        format: basic_string_view<i8, CharTraitsI8>,
        args: u32,
    ) {
        let elems: [FmtElm; 1] = [FmtElm::new(args as i32)];
        Self::add_with_elms(this, format, span::<FmtElm, *const FmtElm>::from_arr::<1>(&raw const elems));
    }

    #[inline]
    pub unsafe fn add_with_args_string_view_u16(
        this: *mut Self,
        format: basic_string_view<i8, CharTraitsI8>,
        args: u16,
    ) {
        let elems: [FmtElm; 1] = [FmtElm::new(args as i32)];
        Self::add_with_elms(this, format, span::<FmtElm, *const FmtElm>::from_arr::<1>(&raw const elems));
    }

    #[inline]
    pub unsafe fn add_with_args_name(
        this: *mut Self,
        format: basic_string_view<i8, CharTraitsI8>,
        args: TaggedObject,
        args_3: Tagged<Name>,
    ) {
        let elems: [FmtElm; 2] = [FmtElm::from_tagged_object(args), FmtElm::from_tagged::<Name>(args_3)];
        Self::add_with_elms(this, format, span::<FmtElm, *const FmtElm>::from_arr::<2>(&raw const elems));
    }

    #[inline]
    pub unsafe fn output_to_std_out(this: *mut Self) { Self::output_to_file(this, *stdout.p()); }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length as i32 }

    pub const INITIAL_CAPACITY: i32 = 16;

    #[inline]
    pub unsafe fn full(this: *const Self) -> bool { (*this).capacity.wrapping_sub((*this).length) == 1 }
}

pub trait New<T>: Sized {
    unsafe fn new(value: T) -> FmtElm;
}

impl New<i32> for FmtElm {
    #[inline(always)]
    unsafe fn new(value: i32) -> Self { FmtElm::new(value) }
}

impl New<*const i8> for FmtElm {
    #[inline(always)]
    unsafe fn new(value: *const i8) -> Self { FmtElm::from_str(value) }
}

pub trait New_2<T, T_2>: Sized {
    unsafe fn new(value: T) -> FmtElm;
}

impl<T: Copy> New_2<Tagged<T>, T> for FmtElm {
    #[inline(always)]
    unsafe fn new(value: Tagged<T>) -> Self { FmtElm::from_tagged::<T>(value) }
}

impl New_2<TaggedObject, Object> for FmtElm {
    #[inline(always)]
    unsafe fn new(value: TaggedObject) -> Self { FmtElm::from_tagged_object(value) }
}

impl New_2<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt> for FmtElm {
    #[inline(always)]
    unsafe fn new(value: TaggedUnion<UnionHeapNumberBigInt, TaggedObject>) -> Self { FmtElm::from_tagged_js_any(value) }
}

impl New<*mut rt::c_void> for FmtElm {
    #[inline(always)]
    unsafe fn new(value: *mut rt::c_void) -> Self { FmtElm::from_void(value) }
}

pub trait Add<Args0, Args3, Args6>: Sized {
    unsafe fn add(
        this: *mut StringStream,
        format: basic_string_view<i8, CharTraitsI8>,
        args: Args0,
        args_3: i32,
        args_4: Args0,
        args_5: Args3,
        args_6: i32,
        args_7: i32,
        args_8: Args6,
    );
}

impl<Args0: Copy> Add<Args0, i32, i32> for StringStream
where
    FmtElm: New<Args0>,
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        format: basic_string_view<i8, CharTraitsI8>,
        args: Args0,
        args_3: i32,
        args_4: Args0,
        args_5: i32,
        args_6: i32,
        args_7: i32,
        args_8: i32,
    ) {
        StringStream::add_with_args_i32::<Args0>(this, format, args, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

impl Add<i32, i8, *const i8> for StringStream {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        format: basic_string_view<i8, CharTraitsI8>,
        args: i32,
        args_3: i32,
        args_4: i32,
        args_5: i8,
        args_6: i32,
        args_7: i32,
        args_8: *const i8,
    ) {
        StringStream::add_with_args_i32_i32(this, format, args, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

pub const MENTIONED_OBJECT_CACHE_MAX_SIZE: i32 = 256;

impl HeapStringAllocator {
    pub unsafe fn allocate(this: *mut Self, bytes: u32) -> *mut i8 {
        (*this).space = new_array::<i8>(bytes as usize);
        (*this).space
    }
}

impl FixedStringAllocator {
    pub unsafe fn allocate(this: *mut Self, bytes: u32) -> *mut i8 {
        check_le_3!(bytes, (*this).length, c"bytes <= length_");
        (*this).buffer
    }

    pub unsafe fn grow(this: *mut Self, old: *mut u32) -> *mut i8 {
        *old = (*this).length;
        (*this).buffer
    }
}

impl StringStream {
    pub unsafe fn put(this: *mut Self, c: i8) -> bool {
        if Self::full(this) {
            return false;
        }
        // Since the trailing '\0' is not accounted for in length fullness is
        // indicated by a difference of 1 between length and capacity. Thus when
        // reaching a difference of 2 we need to grow the buffer.
        if (*this).length == (*this).capacity.wrapping_sub(2) {
            let mut new_capacity = (*this).capacity;
            let new_buffer: *mut i8 = ((**((*this).allocator as *const *const StringAllocatorVtable)).grow)(
                (*this).allocator,
                &raw mut new_capacity,
            );
            if new_capacity > (*this).capacity {
                (*this).capacity = new_capacity;
                (*this).buffer = new_buffer;
            } else {
                // Reached the end of the available buffer.
                (*this).length = (*this).capacity.wrapping_sub(1); // Indicate fullness of the stream.
                *(*this).buffer.offset((*this).length.wrapping_sub(4) as isize) = b'.' as i8;
                *(*this).buffer.offset((*this).length.wrapping_sub(3) as isize) = b'.' as i8;
                *(*this).buffer.offset((*this).length.wrapping_sub(2) as isize) = b'.' as i8;
                *(*this).buffer.offset((*this).length.wrapping_sub(1) as isize) = b'\n' as i8;
                *(*this).buffer.offset((*this).length as isize) = 0;
                return false;
            }
        }
        *(*this).buffer.offset((*this).length as isize) = c;
        *(*this).buffer.offset((*this).length.wrapping_add(1) as isize) = 0;
        (*this).length = (*this).length.wrapping_add(1);
        true
    }
}

/// A control character is one that configures a format element.  For
/// instance, in %.5s, .5 are control characters.
pub unsafe fn is_control_char(c: i8) -> bool {
    match c as u8 {
        b'0' | b'1' | b'2' | b'3' | b'4' | b'5' | b'6' | b'7' | b'8' | b'9' | b'.' | b'-' => true,
        _ => false,
    }
}

impl StringStream {
    pub unsafe fn add_with_elms(
        this: *mut Self,
        format: basic_string_view<i8, CharTraitsI8>,
        elms: span<FmtElm, *const FmtElm>,
    ) {
        // If we already ran out of space then return immediately.
        if Self::full(this) {
            return;
        }
        let mut offset: usize = 0;
        let mut elm: usize = 0;
        while offset < format.length() {
            if *format.index(offset) as u8 != b'%' || elm == elms.size() {
                Self::put(this, *format.index(offset));
                offset += 1;
                continue;
            }
            // Read this formatting directive into a temporary buffer
            rt::local!(temp, array<i8, 24>);
            let mut format_length: i32 = 0;
            // Skip over the whole control character sequence until the
            // format element type
            *array::<i8, 24>::index(temp, {
                let v = format_length;
                format_length = v.wrapping_add(1);
                v
            } as usize) = *format.index(offset);
            offset = offset.wrapping_add(1);
            while offset < format.length() && is_control_char(*format.index(offset)) {
                *array::<i8, 24>::index(temp, {
                    let v = format_length;
                    format_length = v.wrapping_add(1);
                    v
                } as usize) = *format.index(offset);
                offset += 1;
            }
            if offset >= format.length() {
                return;
            }
            let type_ = *format.index(offset);
            let v = format_length;
            format_length = v.wrapping_add(1);
            *array::<i8, 24>::index(temp, v as usize) = type_;
            *array::<i8, 24>::index(temp, format_length as usize) = 0;
            offset += 1;
            let mut current = *elms.index(elm);
            elm = elm.wrapping_add(1);
            match type_ as u8 {
                b's' => {
                    let value = *current.data.u_c_str();
                    Self::add(this, basic_string_view::<i8, CharTraitsI8>::from_s(value));
                }
                b'w' => {
                    let value = **current.data.u_lc_str();
                    let mut i: i32 = 0;
                    while i < value.length() {
                        Self::put(this, *value.index(i as usize) as i8);
                        i += 1;
                    }
                }
                b'o' => {
                    let obj = TaggedObject::with_o(*current.data.u_obj());
                    Self::print_object(this, obj);
                }
                b'k' => {
                    let value = *current.data.u_int();
                    if 0x20 <= value && value <= 0x7F {
                        Self::put(this, value as i8);
                    } else if value <= 0xFF {
                        Self::add_with_args::<i32>(
                            this,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"\\x%02x".as_ptr(),
                                __size: 6,
                                _of: std::marker::PhantomData,
                            },
                            value,
                        );
                    } else {
                        Self::add_with_args::<i32>(
                            this,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"\\u%04x".as_ptr(),
                                __size: 6,
                                _of: std::marker::PhantomData,
                            },
                            value,
                        );
                    }
                }
                b'i' | b'd' | b'u' | b'x' | b'c' | b'X' => {
                    let value = *current.data.u_int();
                    rt::local!(formatted, array<i8, 24>);
                    let length = sn_print_f(
                        <span<i8>>::from_array::<array<i8, 24>, 24>(formatted),
                        array::<i8, 24>::data(temp),
                        rt::va!(value),
                    );
                    Self::add(
                        this,
                        basic_string_view::<i8, CharTraitsI8>::with_s(
                            array::<i8, 24>::data(formatted),
                            length as usize,
                        ),
                    );
                }
                b'f' | b'g' | b'G' | b'e' | b'E' => {
                    let value = current.data.u_double;
                    if isinf_f64(value) {
                        Self::add(
                            this,
                            if value < 0.0 {
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"-inf".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                }
                            } else {
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"inf".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                }
                            },
                        );
                    } else if isnan_f64(value) {
                        Self::add(
                            this,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"nan".as_ptr(),
                                __size: 3,
                                _of: std::marker::PhantomData,
                            },
                        );
                    } else {
                        rt::local!(formatted, array<i8, 28>);
                        sn_print_f(
                            <span<i8>>::from_array::<array<i8, 28>, 28>(formatted),
                            array::<i8, 24>::data(temp),
                            rt::va!(value),
                        );
                        Self::add(
                            this,
                            basic_string_view::<i8, CharTraitsI8>::from_s(array::<i8, 28>::data(formatted)),
                        );
                    }
                }
                b'p' => {
                    let value = *current.data.u_pointer();
                    rt::local!(formatted, array<i8, 20>);
                    sn_print_f(
                        <span<i8>>::from_array::<array<i8, 20>, 20>(formatted),
                        array::<i8, 24>::data(temp),
                        rt::va!(value),
                    );
                    Self::add(this, basic_string_view::<i8, CharTraitsI8>::from_s(array::<i8, 20>::data(formatted)));
                }
                _ => {
                    unreachable!();
                }
            }
        }
        // Verify that the buffer is 0-terminated
    }

    pub unsafe fn print_object(this: *mut Self, o: TaggedObject) {
        short_print_string_stream(o, this);
        if is_string(o) {
            if String::length(cast::<TaggedObject, Tagged<String>, String, Object>(o).arrow())
                <= String::MAX_SHORT_PRINT_LENGTH
            {
                return;
            }
        } else if is_any_hole(o) || is_number(o) || is_oddball(o) {
            return;
        }
        if is_heap_object(o) && matches!((*this).object_print_mode, ObjectPrintMode::PrintObjectVerbose) {
            // TODO(delphick): Consider whether we can get the isolate without using
            // TLS.
            let isolate = Isolate::Current();
            let debug_object_cache = Isolate::string_stream_debug_object_cache(isolate);
            let mut i: usize = 0;
            while i < VectorHeapObjectHandleAllocator::size(debug_object_cache) {
                if (*VectorHeapObjectHandleAllocator::index(debug_object_cache, i)).deref_heap_object().base.eq(o.base)
                {
                    Self::add_with_args::<i32>(
                        this,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"#%d#".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        },
                        i as i32,
                    );
                    return;
                }
                i += 1;
            }
            if VectorHeapObjectHandleAllocator::size(debug_object_cache) < MENTIONED_OBJECT_CACHE_MAX_SIZE as usize {
                Self::add_with_args::<i32>(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"#%d#".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    VectorHeapObjectHandleAllocator::size(debug_object_cache) as i32,
                );
                VectorHeapObjectHandleAllocator::push_back_move_move(
                    debug_object_cache,
                    handle::<TaggedHeapObject, HeapObject>(
                        cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(o),
                        isolate,
                    ),
                );
            } else {
                Self::add_with_args_string_view_tagged::<TaggedObject, Object>(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"@%p".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    o,
                );
            }
        }
    }

    pub unsafe fn to_c_string(this: *const Self) -> UniquePtrI8Array {
        let str_ = new_array::<i8>((*this).length.wrapping_add(1) as usize);
        mem_copy(str_ as *mut rt::c_void, (*this).buffer as *const rt::c_void, (*this).length as usize);
        *str_.offset((*this).length as isize) = 0;
        UniquePtrI8Array::with_ptr(str_)
    }

    pub unsafe fn log(this: *mut Self, isolate: *mut Isolate) {
        if (*V8_FLAGS.p()).log.to_bool() {
            V8FileLogger::string_event(Isolate::v8_file_logger(isolate), c"StackDump".as_ptr(), (*this).buffer);
        }
    }

    /// Getting the message out.
    pub unsafe fn output_to_file(this: *mut Self, out: *mut IOFILE) {
        // Dump the output to stdout, but make sure to break it up into
        // manageable chunks to avoid losing parts of the output in the OS
        // printing code. This is a problem on Windows in particular; see
        // the v_print() function implementations in platform-win32.cc.
        let mut position: u32 = 0;
        let mut next: u32 = 0;
        while {
            next = position.wrapping_add(2048);
            next
        } < (*this).length
        {
            let save = *(*this).buffer.offset(next as isize);
            *(*this).buffer.offset(next as isize) = 0;
            print_f_io_file(out, c"%s".as_ptr(), rt::va!((*this).buffer.offset(position as isize)));
            *(*this).buffer.offset(next as isize) = save;
            position = next;
        }
        print_f_io_file(out, c"%s".as_ptr(), rt::va!((*this).buffer.offset(position as isize)));
    }

    pub unsafe fn to_string(this: *mut Self, isolate: *mut Isolate) -> DirectHandle<String> {
        DirectHandle::from_handle(
            Factory::new_string_from_utf8(
                Isolate::factory(isolate),
                basic_string_view::<i8, CharTraitsI8>::with_s((*this).buffer, (*this).length as usize),
                AllocationType::Young,
            )
            .to_handle_checked(),
        )
    }

    pub unsafe fn clear_mentioned_object_cache(isolate: *mut Isolate) {
        Isolate::set_string_stream_current_security_token(isolate, TaggedObject::new());
        if Isolate::string_stream_debug_object_cache(isolate).is_null() {
            Isolate::set_string_stream_debug_object_cache(
                isolate,
                rt::new_at(
                    rt::operator_new(size_of::<VectorHeapObjectHandleAllocator>())
                        as *mut VectorHeapObjectHandleAllocator,
                    VectorHeapObjectHandleAllocator::new(),
                ),
            );
        }
        VectorHeapObjectHandleAllocator::clear(Isolate::string_stream_debug_object_cache(isolate));
    }

    pub unsafe fn put_string(this: *mut Self, str_: Tagged<String>) -> bool {
        Self::put_string_with_start(this, str_, 0, String::length(str_.arrow()) as i32)
    }

    pub unsafe fn put_string_with_start(this: *mut Self, str_: Tagged<String>, start: i32, end: i32) -> bool {
        rt::object!(stream = StringCharacterStream::construct(str_, start as u32));
        let mut i = start;
        while i < end && StringCharacterStream::has_more(stream) {
            let mut c = StringCharacterStream::get_next(stream);
            if c >= 127 || c < 32 {
                c = b'?' as u16;
            }
            if !Self::put(this, c as i8) {
                // Output was truncated.
                return false;
            }
            i += 1;
        }
        true
    }

    /// Object printing support.
    pub unsafe fn print_name(this: *mut Self, name: TaggedObject) {
        if is_string(name) {
            let str_ = cast::<TaggedObject, Tagged<String>, String, Object>(name);
            if String::length(str_.arrow()) > 0 {
                Self::put_string(this, str_);
            } else {
                Self::add(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"/* anonymous */".as_ptr(),
                        __size: 15,
                        _of: std::marker::PhantomData,
                    },
                );
            }
        } else {
            Self::add_with_args_string_view_tagged::<TaggedObject, Object>(
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"%o".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
                name,
            );
        }
    }

    pub unsafe fn print_using_map(this: *mut Self, isolate: *mut Isolate, js_object: Tagged<JSObject>) {
        let map = HeapObject::map(js_object.arrow() as *const HeapObject);
        if Map::is_dictionary_map(map.arrow()) {
            return;
        }
        let descs = Map::instance_descriptors(map.arrow());
        let mut range = Map::iterate_own_descriptors(map.arrow());
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            let details = DescriptorArray::get_details(descs.arrow(), i);
            if matches!(details.location(), PropertyLocation::Field) {
                let key = TaggedObject::from_tagged_impl(DescriptorArray::get_key(descs.arrow(), i).base.base);
                if is_string(key) || is_number(key) {
                    let mut len: i32 = 3;
                    if is_string(key) {
                        len = String::length(cast::<TaggedObject, Tagged<String>, String, Object>(key).arrow()) as i32;
                    }
                    while len < 18 {
                        Self::put(this, b' ' as i8);
                        len += 1;
                    }
                    if is_string(key) {
                        Self::put_string(this, cast::<TaggedObject, Tagged<String>, String, Object>(key));
                    } else {
                        short_print(key, *stdout.p());
                    }
                    Self::add(
                        this,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c": ".as_ptr(),
                            __size: 2,
                            _of: std::marker::PhantomData,
                        },
                    );
                    let index = FieldIndex::for_descriptor(map, i);
                    let value = JSObject::raw_fast_property_at(js_object.arrow(), index).base;
                    Self::add_with_args_string_view_tagged::<TaggedObject, Object>(
                        this,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"%o\n".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData,
                        },
                        value,
                    );
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
    }

    pub unsafe fn print_fixed_array(this: *mut Self, array: Tagged<FixedArray>, limit: u32) {
        let mut i: u32 = 0;
        while i < 10 && i < limit {
            'next: {
                let element = <TaggedArrayBase<FixedArray, Object>>::get(
                    array.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                );
                if is_the_hole_object(element) {
                    break 'next;
                }
                for _ in 1..18i32 {
                    Self::put(this, b' ' as i8);
                }
                Self::add_with_args_object(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"%d: %o\n".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    i,
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        array.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                );
            }
            i += 1;
        }
        if limit >= 10 {
            Self::add(
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"                  ...\n".as_ptr(),
                    __size: 22,
                    _of: std::marker::PhantomData,
                },
            );
        }
    }

    pub unsafe fn print_byte_array(this: *mut Self, byte_array: Tagged<ByteArray>) {
        let limit = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            byte_array.arrow() as *const FixedArrayBase
        ));
        let mut i: u32 = 0;
        while i < 10 && i < limit {
            let b = <PrimitiveArrayBase<ByteArray, u8>>::get(
                byte_array.arrow() as *const PrimitiveArrayBase<ByteArray, u8>,
                i as i32,
            );
            Self::add_with_args_u8(
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"             %d: %3d 0x%02x".as_ptr(),
                    __size: 27,
                    _of: std::marker::PhantomData,
                },
                i,
                b,
                b,
            );
            if b >= b' ' && b <= b'~' {
                Self::add_with_args_string_view_u8(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c" '%c'".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    b,
                );
            } else if b == b'\n' {
                Self::add(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c" '\n'".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                );
            } else if b == 13 {
                Self::add(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c" '\r'".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                );
            } else if b >= 1 && b <= 26 {
                Self::add_with_args::<i32>(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c" ^%c".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    b as i32 + b'A' as i32 - 1,
                );
            }
            Self::add(
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"\n".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            i += 1;
        }
        if limit >= 10 {
            Self::add(
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"                  ...\n".as_ptr(),
                    __size: 22,
                    _of: std::marker::PhantomData,
                },
            );
        }
    }

    /// Mentioned object cache support.
    pub unsafe fn print_mentioned_object_cache(this: *mut Self, isolate: *mut Isolate) {
        if matches!((*this).object_print_mode, ObjectPrintMode::PrintObjectConcise) {
            return;
        }
        let debug_object_cache = Isolate::string_stream_debug_object_cache(isolate);
        Self::add(
            this,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"-- ObjectCacheKey --\n\n".as_ptr(),
                __size: 22,
                _of: std::marker::PhantomData,
            },
        );
        let mut i: usize = 0;
        while i < VectorHeapObjectHandleAllocator::size(debug_object_cache) {
            let printee = (*VectorHeapObjectHandleAllocator::index(debug_object_cache, i)).deref_heap_object();
            Self::add_with_args_void_string_view(
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c" #%d# %p: ".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                i as i32,
                printee.base.ptr() as *mut rt::c_void,
            );
            tagged_impl::short_print_string_stream::<{ HeapObjectReferenceType::STRONG as i32 }>(printee.base, this);
            Self::add(
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"\n".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            if is_js_object_heap_object(printee) {
                if is_js_primitive_wrapper_heap_object(printee) {
                    Self::add_with_args_string_view_tagged::<
                        TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                        UnionHeapNumberBigInt,
                    >(
                        this,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"           value(): %o\n".as_ptr(),
                            __size: 23,
                            _of: std::marker::PhantomData,
                        },
                        JSPrimitiveWrapper::value(
                            cast::<TaggedHeapObject, Tagged<JSPrimitiveWrapper>, JSPrimitiveWrapper, HeapObject>(
                                printee,
                            )
                            .arrow(),
                        ),
                    );
                }
                Self::print_using_map(
                    this,
                    isolate,
                    cast::<TaggedHeapObject, Tagged<JSObject>, JSObject, HeapObject>(printee),
                );
                if is_js_array_heap_object(printee) {
                    let array = cast::<TaggedHeapObject, Tagged<JSArray>, JSArray, HeapObject>(printee);
                    if JSObject::has_object_elements(array.arrow() as *const JSObject) {
                        let mut limit = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                            cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(
                                JSObject::elements(array.arrow() as *const JSObject),
                            )
                            .arrow() as *const FixedArrayBase,
                        ));
                        let length: u32 = rt::f64_to_u32(Object::number_value(JSArray::length(
                            cast::<Tagged<JSArray>, Tagged<JSArray>, JSArray, JSArray>(array).arrow(),
                        )));
                        if length < limit {
                            limit = length;
                        }
                        Self::print_fixed_array(
                            this,
                            cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(
                                JSObject::elements(array.arrow() as *const JSObject),
                            ),
                            limit,
                        );
                    }
                }
            } else if is_byte_array_heap_object(printee) {
                Self::print_byte_array(
                    this,
                    cast::<TaggedHeapObject, Tagged<ByteArray>, ByteArray, HeapObject>(printee),
                );
            } else if is_fixed_array_heap_object(printee) {
                let mut limit = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                    cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(printee).arrow()
                        as *const FixedArrayBase,
                ));
                Self::print_fixed_array(
                    this,
                    cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(printee),
                    limit,
                );
            }
            i += 1;
        }
    }

    pub unsafe fn print_security_token_if_changed(this: *mut Self, isolate: *mut Isolate, fun: Tagged<JSFunction>) {
        let token = Context::security_token(JSFunction::native_context(fun.arrow()).arrow() as *const Context);
        // Use safe_equals because the cached token might be a stale pointer.
        if token.base.safe_equals(Isolate::string_stream_current_security_token(isolate).base) {
            Self::add_with_args_string_view_tagged::<TaggedObject, Object>(
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Security context: %o\n".as_ptr(),
                    __size: 21,
                    _of: std::marker::PhantomData,
                },
                token,
            );
            Isolate::set_string_stream_current_security_token(isolate, token);
        }
    }

    pub unsafe fn print_function(
        this: *mut Self,
        isolate: *mut Isolate,
        fun: Tagged<JSFunction>,
        receiver: TaggedObject,
    ) {
        Self::print_prototype(this, isolate, fun, receiver);
    }

    pub unsafe fn print_prototype(
        this: *mut Self,
        isolate: *mut Isolate,
        fun: Tagged<JSFunction>,
        mut receiver: TaggedObject,
    ) {
        let mut name =
            TaggedObject::from_tagged_impl(SharedFunctionInfo::name(JSFunction::shared(fun.arrow()).arrow()).base.base);
        let mut print_name = false;
        if is_null_or_undefined(receiver)
            || is_tdz_hole_object(receiver)
            || is_js_proxy(receiver)
            || is_wasm_object(receiver)
        {
            print_name = true;
        } else if !Isolate::context(isolate).base.is_null() {
            if !is_js_object(receiver) {
                TaggedObject::assign(
                    &raw mut receiver,
                    Map::prototype(Object::get_prototype_chain_root_map(receiver, isolate).arrow()).base.base,
                );
            }
            {
                rt::local!(
                    iter = PrototypeIterator::construct_tagged(
                        isolate,
                        <Tagged<JSReceiver>>::from_tagged::<JSObject>(cast::<
                            TaggedObject,
                            Tagged<JSObject>,
                            JSObject,
                            Object,
                        >(receiver)),
                        WhereToStart::StartAtReceiver,
                        WhereToEnd::END_AT_NULL
                    )
                );
                while !PrototypeIterator::is_at_end(iter) {
                    if !is_js_object_heap_object(
                        PrototypeIterator::get_current::<TaggedJSPrototype, Union<JSReceiver, Null>>(iter).base,
                    ) {
                        break;
                    }
                    let key = JSObject::slow_reverse_lookup(
                        PrototypeIterator::get_current::<Tagged<JSObject>, JSObject>(iter).arrow(),
                        TaggedObject::from_tagged_impl(fun.base.base),
                    );
                    if !is_undefined_object(key) {
                        if !is_string(name)
                            || !is_string(key)
                            || !String::equals(
                                cast::<TaggedObject, Tagged<String>, String, Object>(name).arrow(),
                                cast::<TaggedObject, Tagged<String>, String, Object>(key),
                            )
                        {
                            print_name = true;
                        }
                        if is_string(name)
                            && String::length(cast::<TaggedObject, Tagged<String>, String, Object>(name).arrow()) == 0
                        {
                            print_name = false;
                        }
                        name = key;
                        break;
                    }
                    PrototypeIterator::advance(iter);
                }
            }
        }
        Self::print_name(this, name);
        // Also known as - if the name in the function doesn't match the name under
        // which it was looked up.
        if print_name {
            Self::add(
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(aka ".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
            );
            Self::print_name(
                this,
                TaggedObject::from_tagged_impl(
                    SharedFunctionInfo::name(JSFunction::shared(fun.arrow()).arrow()).base.base,
                ),
            );
            Self::put(this, b')' as i8);
        }
    }
}

impl HeapStringAllocator {
    pub unsafe fn grow(this: *mut Self, bytes: *mut u32) -> *mut i8 {
        let new_bytes = (*bytes).wrapping_mul(2);
        // Check for overflow.
        if new_bytes <= *bytes {
            return (*this).space;
        }
        let new_space = new_array::<i8>(new_bytes as usize);
        if new_space.is_null() {
            return (*this).space;
        }
        mem_copy(new_space as *mut rt::c_void, (*this).space as *const rt::c_void, *bytes as usize);
        *bytes = new_bytes;
        delete_array::<i8>((*this).space);
        (*this).space = new_space;
        new_space
    }
}
