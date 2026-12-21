// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/string-stream.cc, src/strings/string-stream.h

use std::ptr;
use crate::imports::stdout;
use crate::lib::array::array;
use crate::lib::math::{isinf_f64, isnan_f64};
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray};
use crate::lib::span::span;
use crate::lib::string_view::string_view;
use crate::lib::vector::VectorHeapObjectHandle;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::base::logging::{check_le, unreachable};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strings::snprintf;
use crate::src::base::vector::Vector;
use crate::src::common::globals::{AllocationType, WhereToStart};
use crate::src::date::date::Add;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle_2, handle};
use crate::src::logging::log::log;
use crate::src::objects::tagged_impl;
use crate::src::objects::casting::cast;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::heap_object::{
    HeapObject, is_byte_array_heap_object, is_fixed_array_heap_object, is_js_array_heap_object, is_js_object,
    is_js_object_heap_object, is_js_primitive_wrapper_heap_object, is_js_proxy, is_oddball, is_string, is_wasm_object,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSPrimitiveWrapper};
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{is_heap_object, is_number};
use crate::src::objects::objects::{Object, short_print, short_print_string_stream};
use crate::src::objects::oddball_predicates::{
    is_any_hole, is_null_or_undefined, is_tdz_hole_object, is_the_hole_object, is_undefined_object,
};
use crate::src::objects::property_details::PropertyLocation;
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use crate::src::objects::string::{String, StringCharacterStream};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::union::{JSAny, JSPrototype};
use crate::src::utils::allocation::{delete_array, new_array};
use crate::src::utils::memcopy::mem_copy;
use crate::src::utils::utils::printf_io_file;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::property_details::PropertyKind};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringAllocator {
    pub vptr: Ptr<rt::Table>,
}

impl StringAllocator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(STRING_ALLOCATOR_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}

    /// Allocate a number of bytes.
    #[inline(always)]
    pub unsafe fn allocate(&self, bytes: u32) -> Ptr<i8> {
        Ptr::new(((*self.p().cast::<Ptr<StringAllocatorVtable>>()).allocate)(self.p().raw(), bytes))
    }

    /// Allocate a larger number of bytes and copy the old buffer to the new one.
    /// bytes is an input and output parameter passing the old size of the buffer
    /// and returning the new size.  If allocation fails then we return the old
    /// buffer and do not increase the size.
    #[inline(always)]
    pub unsafe fn grow(&self, bytes: Ptr<u32>) -> Ptr<i8> {
        Ptr::new(((*self.p().cast::<Ptr<StringAllocatorVtable>>()).grow)(self.p().raw(), bytes.raw()))
    }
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
    type_info: ptr::null(),
    slots: StringAllocatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    pub space: Ptr<i8>,
}

rt::derives!(HeapStringAllocator, base: StringAllocator);

impl HeapStringAllocator {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: StringAllocator::new(), space: Ptr::null() };
        this.vptr = Ptr::new(rt::table!(HEAP_STRING_ALLOCATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        delete_array(self.space);
        StringAllocator::destroy(self);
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
    unsafe fn destroy(this: *mut HeapStringAllocator) { HeapStringAllocator::destroy(&*this) }
}

pub static HEAP_STRING_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<HeapStringAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HeapStringAllocatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            allocate: |p0, p1| unsafe { (*p0).allocate(p1).raw() },
            grow: |p0, p1| unsafe { (*p0).grow(Ptr::new(p1)).raw() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedStringAllocator {
    pub base: StringAllocator,
    pub buffer: Ptr<i8>,
    pub length: u32,
}

rt::derives!(FixedStringAllocator, base: StringAllocator);

impl FixedStringAllocator {
    #[inline]
    pub unsafe fn new(buffer: Ptr<i8>, length: u32) -> Self {
        let mut this = Self { base: StringAllocator::new(), buffer, length };
        this.vptr = Ptr::new(rt::table!(FIXED_STRING_ALLOCATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { StringAllocator::destroy(self); }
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
        type_info: ptr::null(),
        slots: FixedStringAllocatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            allocate: |p0, p1| unsafe { (*p0).allocate(p1).raw() },
            grow: |p0, p1| unsafe { (*p0).grow(Ptr::new(p1)).raw() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallStringOptimizedAllocator {
    pub base: StringAllocator,
    pub vector: Ptr<SmallVector<i8, 128>>,
}

rt::derives!(SmallStringOptimizedAllocator, base: StringAllocator);

impl SmallStringOptimizedAllocator {
    #[inline]
    pub unsafe fn destroy(&self) { StringAllocator::destroy(self); }

    #[inline]
    pub unsafe fn new(vector: Ptr<SmallVector<i8, 128>>) -> Self {
        let mut this = Self { base: StringAllocator::new(), vector };
        this.vptr = Ptr::new(rt::table!(SMALL_STRING_OPTIMIZED_ALLOCATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn allocate(&self, bytes: u32) -> Ptr<i8> {
        self.vector.resize(bytes as usize);
        self.vector.data_mut()
    }

    #[inline]
    pub unsafe fn grow(&self, bytes: Ptr<u32>) -> Ptr<i8> {
        let new_bytes = (*bytes).wrapping_mul(2);
        // Check for overflow.
        if new_bytes <= *bytes {
            return self.vector.data_mut();
        }
        self.vector.resize(new_bytes as usize);
        *bytes.m() = new_bytes;
        self.vector.data_mut()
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
        type_info: ptr::null(),
        slots: SmallStringOptimizedAllocatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            allocate: |p0, p1| unsafe { (*p0).allocate(p1).raw() },
            grow: |p0, p1| unsafe { (*p0).grow(Ptr::new(p1)).raw() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringStream {
    pub allocator: Ptr<StringAllocator>,
    pub object_print_mode: ObjectPrintMode,
    pub capacity: u32,
    /// does not include terminating 0-character
    pub length: u32,
    pub buffer: Ptr<i8>,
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
    pub unsafe fn u_int(&self) -> Ptr<i32> { Ptr::new(&raw const self.u_double as *mut i32) }

    #[inline(always)]
    pub unsafe fn u_c_str(&self) -> Ptr<Ptr<i8>> { Ptr::new(&raw const self.u_double as *mut Ptr<i8>) }

    #[inline(always)]
    pub unsafe fn u_lc_str(&self) -> Ptr<Ptr<Vector<u16>>> {
        Ptr::new(&raw const self.u_double as *mut Ptr<Vector<u16>>)
    }

    #[inline(always)]
    pub unsafe fn u_obj(&self) -> Ptr<usize> { Ptr::new(&raw const self.u_double as *mut usize) }

    #[inline(always)]
    pub unsafe fn u_handle(&self) -> Ptr<Ptr<usize>> { Ptr::new(&raw const self.u_double as *mut Ptr<usize>) }

    #[inline(always)]
    pub unsafe fn u_pointer(&self) -> Ptr<Ptr<rt::c_void>> {
        Ptr::new(&raw const self.u_double as *mut Ptr<rt::c_void>)
    }
}

impl FmtElm {
    #[inline]
    pub unsafe fn new(value: i32) -> Self {
        let this = Self::from_fmt_elm_type(FmtElmType::INT);
        // NOLINT
        *this.data.u_int().m() = value;
        this
    }

    #[inline]
    pub unsafe fn from_str(value: Ptr<i8>) -> Self {
        let this = Self::from_fmt_elm_type(FmtElmType::C_STR);
        // NOLINT
        *this.data.u_c_str().m() = value;
        this
    }

    #[inline]
    pub unsafe fn from_tagged<T: Copy>(value: Tagged<T>) -> Self {
        let this = Self::from_fmt_elm_type(FmtElmType::OBJ);
        // NOLINT
        *this.data.u_obj().m() = value.base.base.ptr();
        this
    }

    #[inline]
    pub unsafe fn from_tagged_object(value: TaggedObject) -> Self {
        let this = Self::from_fmt_elm_type(FmtElmType::OBJ);
        // NOLINT
        *this.data.u_obj().m() = value.ptr();
        this
    }

    #[inline]
    pub unsafe fn from_tagged_js_any(value: TaggedUnion<JSAny, TaggedObject>) -> Self {
        let this = Self::from_fmt_elm_type(FmtElmType::OBJ);
        // NOLINT
        *this.data.u_obj().m() = value.ptr();
        this
    }

    #[inline]
    pub unsafe fn from_void(value: Ptr<rt::c_void>) -> Self {
        let this = Self::from_fmt_elm_type(FmtElmType::POINTER);
        // NOLINT
        *this.data.u_pointer().m() = value;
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
    pub unsafe fn new(allocator: Ptr<StringAllocator>, object_print_mode: ObjectPrintMode) -> Self {
        let mut this = Self {
            allocator,
            object_print_mode,
            capacity: Self::INITIAL_CAPACITY as u32,
            length: 0,
            buffer: Ptr::null(),
        };
        this.buffer = this.allocator.allocate(Self::INITIAL_CAPACITY as u32);
        *this.buffer.add(0).m() = 0;
        this
    }

    #[inline]
    pub unsafe fn add(&self, format: string_view) { self.add_with_elms(format, span::new()); }

    #[inline]
    pub unsafe fn add_with_args_str_i32(
        &self,
        format: string_view,
        args: Ptr<i8>,
        args_2: Ptr<i8>,
        args_3: i32,
        args_4: i32,
        args_5: i32,
        args_6: i32,
        args_7: i32,
        args_8: i8,
        args_9: i32,
        args_10: i32,
        args_11: Ptr<i8>,
    ) {
        let elems: [FmtElm; 11] = [
            FmtElm::from_str(args),
            FmtElm::from_str(args_2),
            FmtElm::new(args_3),
            FmtElm::new(args_4),
            FmtElm::new(args_5),
            FmtElm::new(args_6),
            FmtElm::new(args_7),
            FmtElm::new(args_8 as i32),
            FmtElm::new(args_9),
            FmtElm::new(args_10),
            FmtElm::from_str(args_11),
        ];
        self.add_with_elms(format, span::from_arr(elems.p()));
    }

    #[inline]
    pub unsafe fn add_with_args_str_string_view(
        &self,
        format: string_view,
        args: Ptr<i8>,
        args_2: Ptr<i8>,
        args_3: i32,
        args_4: i32,
    ) {
        let elems: [FmtElm; 4] =
            [FmtElm::from_str(args), FmtElm::from_str(args_2), FmtElm::new(args_3), FmtElm::new(args_4)];
        self.add_with_elms(format, span::from_arr(elems.p()));
    }

    #[inline]
    pub unsafe fn add_with_args_2<Args0: Copy, Args1: Copy, Args2: Copy, Args6: Copy>(
        &self,
        format: string_view,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: i32,
        args_5: i32,
        args_6: i32,
        args_7: Args6,
    ) where
        FmtElm: New<Args0> + New<Args1> + New<Args2> + New<Args6>,
    {
        let elems: [FmtElm; 7] = [
            <FmtElm as New<Args0>>::new(args),
            <FmtElm as New<Args1>>::new(args_2),
            <FmtElm as New<Args2>>::new(args_3),
            FmtElm::new(args_4),
            FmtElm::new(args_5),
            FmtElm::new(args_6),
            <FmtElm as New<Args6>>::new(args_7),
        ];
        self.add_with_elms(format, span::from_arr(elems.p()));
    }

    #[inline]
    pub unsafe fn add_with_args_tagged<Args0: Copy, Args1: Copy, T: Copy>(
        &self,
        format: string_view,
        args: Args0,
        args_2: Args1,
    ) where
        FmtElm: New<Args0> + NewJsFunction<Args1, T>,
    {
        let elems: [FmtElm; 2] = [<FmtElm as New<Args0>>::new(args), <FmtElm as NewJsFunction<Args1, T>>::new(args_2)];
        self.add_with_elms(format, span::from_arr(elems.p()));
    }

    #[inline]
    pub unsafe fn add_with_args<Args0: Copy>(&self, format: string_view, args: Args0)
    where
        FmtElm: New<Args0>,
    {
        let elems: [FmtElm; 1] = [<FmtElm as New<Args0>>::new(args)];
        self.add_with_elms(format, span::from_arr(elems.p()));
    }

    #[inline]
    pub unsafe fn add_with_args_string_view_tagged<Args0: Copy, T: Copy>(&self, format: string_view, args: Args0)
    where
        FmtElm: NewJsFunction<Args0, T>,
    {
        let elems: [FmtElm; 1] = [<FmtElm as NewJsFunction<Args0, T>>::new(args)];
        self.add_with_elms(format, span::from_arr(elems.p()));
    }

    #[inline]
    pub unsafe fn add_with_args_i32(
        &self,
        format: string_view,
        args: i32,
        args_2: i32,
        args_3: i32,
        args_4: i8,
        args_5: i32,
        args_6: i32,
        args_7: Ptr<i8>,
    ) {
        let elems: [FmtElm; 7] = [
            FmtElm::new(args),
            FmtElm::new(args_2),
            FmtElm::new(args_3),
            FmtElm::new(args_4 as i32),
            FmtElm::new(args_5),
            FmtElm::new(args_6),
            FmtElm::from_str(args_7),
        ];
        self.add_with_elms(format, span::from_arr(elems.p()));
    }

    #[inline]
    pub unsafe fn add_with_args_void_i32(&self, format: string_view, args: i32, args_2: Ptr<rt::c_void>, args_3: i32) {
        let elems: [FmtElm; 3] = [FmtElm::new(args), FmtElm::from_void(args_2), FmtElm::new(args_3)];
        self.add_with_elms(format, span::from_arr(elems.p()));
    }

    #[inline]
    pub unsafe fn add_with_args_void_string_view(&self, format: string_view, args: i32, args_2: Ptr<rt::c_void>) {
        let elems: [FmtElm; 2] = [FmtElm::new(args), FmtElm::from_void(args_2)];
        self.add_with_elms(format, span::from_arr(elems.p()));
    }

    #[inline]
    pub unsafe fn add_with_args_string_view_u8(&self, format: string_view, args: u8) {
        let elems: [FmtElm; 1] = [FmtElm::new(args as i32)];
        self.add_with_elms(format, span::from_arr(elems.p()));
    }

    #[inline]
    pub unsafe fn add_with_args_u8(&self, format: string_view, args: u32, args_2: u8, args_3: u8) {
        let elems: [FmtElm; 3] = [FmtElm::new(args as i32), FmtElm::new(args_2 as i32), FmtElm::new(args_3 as i32)];
        self.add_with_elms(format, span::from_arr(elems.p()));
    }

    #[inline]
    pub unsafe fn add_with_args_object(&self, format: string_view, args: u32, args_2: TaggedObject) {
        let elems: [FmtElm; 2] = [FmtElm::new(args as i32), FmtElm::from_tagged_object(args_2)];
        self.add_with_elms(format, span::from_arr(elems.p()));
    }

    #[inline]
    pub unsafe fn add_with_args_string_view_u32(&self, format: string_view, args: u32) {
        let elems: [FmtElm; 1] = [FmtElm::new(args as i32)];
        self.add_with_elms(format, span::from_arr(elems.p()));
    }

    #[inline]
    pub unsafe fn add_with_args_string_view_u16(&self, format: string_view, args: u16) {
        let elems: [FmtElm; 1] = [FmtElm::new(args as i32)];
        self.add_with_elms(format, span::from_arr(elems.p()));
    }

    #[inline]
    pub unsafe fn add_with_args_name(&self, format: string_view, args: TaggedObject, args_2: Tagged<Name>) {
        let elems: [FmtElm; 2] = [FmtElm::from_tagged_object(args), FmtElm::from_tagged(args_2)];
        self.add_with_elms(format, span::from_arr(elems.p()));
    }

    #[inline]
    pub unsafe fn output_to_std_out(&self) { self.output_to_file(*stdout.p()); }

    #[inline]
    pub unsafe fn length(&self) -> i32 { self.length as i32 }

    pub const INITIAL_CAPACITY: i32 = 16;

    #[inline]
    pub unsafe fn full(&self) -> bool { self.capacity.wrapping_sub(self.length) == 1 }
}

rt::forward!(FmtElm as New<i32>: new(value: i32) -> Self = Self::new);
rt::forward!(FmtElm as New<Ptr<i8>>: new(value: Ptr<i8>) -> Self = Self::from_str);

impl<T: Copy> NewJsFunction<Tagged<T>, T> for FmtElm {
    #[inline(always)]
    unsafe fn new(value: Tagged<T>) -> Self { FmtElm::from_tagged::<T>(value) }
}

rt::forward!(FmtElm as NewJsFunction<TaggedObject, Object>: new(value: TaggedObject) -> Self = Self::from_tagged_object);
rt::forward!(FmtElm as NewJsFunction<TaggedUnion<JSAny, TaggedObject>, JSAny>: new(value: TaggedUnion<JSAny, TaggedObject>) -> Self = Self::from_tagged_js_any);
rt::forward!(FmtElm as New<Ptr<rt::c_void>>: new(value: Ptr<rt::c_void>) -> Self = Self::from_void);

pub trait New<T>: Sized {
    unsafe fn new(value: T) -> FmtElm;
}

pub trait NewJsFunction<T, T_2>: Sized {
    unsafe fn new(value: T) -> FmtElm;
}

impl<Args0: Copy, Args1: Copy, Args2: Copy, Args6: Copy> Add<Args0, Args1, Args2, i32, Args6> for StringStream
where
    FmtElm: New<Args0> + New<Args1> + New<Args2> + New<Args6>,
{
    #[inline(always)]
    unsafe fn add(
        &self,
        format: string_view,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: i32,
        args_5: i32,
        args_6: i32,
        args_7: Args6,
    ) {
        StringStream::add_with_args_2::<Args0, Args1, Args2, Args6>(
            self, format, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

rt::forward!(StringStream as Add<i32, i32, i32, i8, Ptr<i8>>: add(&self, format: string_view, args: i32, args_2: i32, args_3: i32, args_4: i8, args_5: i32, args_6: i32, args_7: Ptr<i8>) = Self::add_with_args_i32);

pub const MENTIONED_OBJECT_CACHE_MAX_SIZE: i32 = 256;

impl HeapStringAllocator {
    pub unsafe fn allocate(&self, bytes: u32) -> Ptr<i8> {
        self.m().space = new_array::<i8>(bytes as usize);
        self.space
    }
}

impl FixedStringAllocator {
    pub unsafe fn allocate(&self, bytes: u32) -> Ptr<i8> {
        check_le!(bytes, self.length, c"bytes <= length_");
        self.buffer
    }

    pub unsafe fn grow(&self, old: Ptr<u32>) -> Ptr<i8> {
        *old.m() = self.length;
        self.buffer
    }
}

impl StringStream {
    pub unsafe fn put(&self, c: i8) -> bool {
        if self.full() {
            return false;
        }
        rt::dcheck!(self.length < self.capacity);
        // Since the trailing '\0' is not accounted for in length fullness is
        // indicated by a difference of 1 between length and capacity. Thus when
        // reaching a difference of 2 we need to grow the buffer.
        if self.length == self.capacity.wrapping_sub(2) {
            let mut new_capacity = self.capacity;
            let new_buffer = self.allocator.grow(new_capacity.p());
            if new_capacity > self.capacity {
                self.m().capacity = new_capacity;
                self.m().buffer = new_buffer;
            } else {
                // Reached the end of the available buffer.
                rt::dcheck!(self.capacity >= 5);
                self.m().length = self.capacity.wrapping_sub(1); // Indicate fullness of the stream.
                *self.buffer.offset(self.length.wrapping_sub(4) as isize).m() = b'.' as i8;
                *self.buffer.offset(self.length.wrapping_sub(3) as isize).m() = b'.' as i8;
                *self.buffer.offset(self.length.wrapping_sub(2) as isize).m() = b'.' as i8;
                *self.buffer.offset(self.length.wrapping_sub(1) as isize).m() = b'\n' as i8;
                *self.buffer.offset(self.length as isize).m() = 0;
                return false;
            }
        }
        *self.buffer.offset(self.length as isize).m() = c;
        *self.buffer.offset(self.length.wrapping_add(1) as isize).m() = 0;
        self.m().length = self.length.wrapping_add(1);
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
    pub unsafe fn add_with_elms(&self, format: string_view, elms: span<FmtElm>) {
        // If we already ran out of space then return immediately.
        if self.full() {
            return;
        }
        let mut offset: usize = 0;
        let mut elm: usize = 0;
        while offset < format.length() {
            if *format.index(offset) as u8 != b'%' || elm == elms.size() {
                self.put(*format.index(offset));
                offset += 1;
                continue;
            }
            // Read this formatting directive into a temporary buffer
            rt::local!(temp, array<i8, 24>);
            let mut format_length: i32 = 0;
            // Skip over the whole control character sequence until the
            // format element type
            *temp
                .index_mut({
                    let v = format_length;
                    format_length = v.wrapping_add(1);
                    v
                } as usize)
                .m() = *format.index(offset);
            offset = offset.wrapping_add(1);
            while offset < format.length() && is_control_char(*format.index(offset)) {
                *temp
                    .index_mut({
                        let v = format_length;
                        format_length = v.wrapping_add(1);
                        v
                    } as usize)
                    .m() = *format.index(offset);
                offset += 1;
            }
            if offset >= format.length() {
                return;
            }
            let type_ = *format.index(offset);
            *temp
                .index_mut({
                    let v = format_length;
                    format_length = v.wrapping_add(1);
                    v
                } as usize)
                .m() = type_;
            *temp.index_mut(format_length as usize).m() = 0;
            offset += 1;
            let current = *elms.index(elm);
            elm = elm.wrapping_add(1);
            match type_ as u8 {
                b's' => {
                    // DCHECK_EQ(FmtElm::C_STR, current.type_);
                    let value = *current.data.u_c_str();
                    self.add(string_view::from_value(value));
                }
                b'w' => {
                    // DCHECK_EQ(FmtElm::LC_STR, current.type_);
                    let value = **current.data.u_lc_str();
                    let mut i: i32 = 0;
                    while i < value.length() {
                        self.put(*value.index(i as usize) as i8);
                        i += 1;
                    }
                }
                b'o' => {
                    // DCHECK_EQ(FmtElm::OBJ, current.type_);
                    let obj = TaggedObject::with_usize(*current.data.u_obj());
                    self.print_object(obj);
                }
                b'k' => {
                    // DCHECK_EQ(FmtElm::INT, current.type_);
                    let value = *current.data.u_int();
                    if 0x20 <= value && value <= 0x7F {
                        self.put(value as i8);
                    } else if value <= 0xFF {
                        self.add_with_args(string_view::of(c"\\x%02x"), value);
                    } else {
                        self.add_with_args(string_view::of(c"\\u%04x"), value);
                    }
                }
                b'i' | b'd' | b'u' | b'x' | b'c' | b'X' => {
                    let value = *current.data.u_int();
                    rt::local!(formatted, array<i8, 24>);
                    let length = snprintf(span::from_array_mut(formatted), temp.data_mut(), rt::va!(value));
                    self.add(string_view::with_value(formatted.data_mut(), length as usize));
                }
                b'f' | b'g' | b'G' | b'e' | b'E' => {
                    let value = current.data.u_double;
                    if isinf_f64(value) {
                        self.add(if value < 0.0 { string_view::of(c"-inf") } else { string_view::of(c"inf") });
                    } else if isnan_f64(value) {
                        self.add(string_view::of(c"nan"));
                    } else {
                        rt::local!(formatted, array<i8, 28>);
                        snprintf(span::from_array_mut(formatted), temp.data_mut(), rt::va!(value));
                        self.add(string_view::from_value(formatted.data_mut()));
                    }
                }
                b'p' => {
                    let value = *current.data.u_pointer();
                    rt::local!(formatted, array<i8, 20>);
                    snprintf(span::from_array_mut(formatted), temp.data_mut(), rt::va!(value));
                    self.add(string_view::from_value(formatted.data_mut()));
                }
                _ => {
                    unreachable!();
                }
            }
        }
        // Verify that the buffer is 0-terminated
        rt::dcheck!(*self.buffer.offset(self.length as isize) == 0);
    }

    pub unsafe fn print_object(&self, o: TaggedObject) {
        short_print_string_stream(o, self.p());
        if is_string(o) {
            if cast::<String, Object, _, Tagged<String>>(o).length() <= String::MAX_SHORT_PRINT_LENGTH {
                return;
            }
        } else if is_any_hole(o) || is_number(o) || is_oddball(o) {
            return;
        }
        if is_heap_object(o) && matches!(self.object_print_mode, ObjectPrintMode::PrintObjectVerbose) {
            // TODO(delphick): Consider whether we can get the isolate without using
            // TLS.
            let isolate = Isolate::Current();
            let debug_object_cache = isolate.string_stream_debug_object_cache();
            let mut i: usize = 0;
            while i < debug_object_cache.size() {
                if (*debug_object_cache.index_mut(i)).deref_heap_object().base.eq(o.base) {
                    self.add_with_args(string_view::of(c"#%d#"), i as i32);
                    return;
                }
                i += 1;
            }
            if debug_object_cache.size() < MENTIONED_OBJECT_CACHE_MAX_SIZE as usize {
                self.add_with_args(string_view::of(c"#%d#"), debug_object_cache.size() as i32);
                debug_object_cache.push_back_move(handle::<_, Handle_2<HeapObject>>(
                    cast::<HeapObject, Object, _, TaggedHeapObject>(o),
                    isolate,
                ));
            } else {
                self.add_with_args_string_view_tagged(string_view::of(c"@%p"), o);
            }
        }
    }

    pub unsafe fn to_c_string(&self) -> UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8> {
        let str_ = new_array::<i8>(self.length.wrapping_add(1) as usize);
        mem_copy(str_.cast(), self.buffer.cast(), self.length as usize);
        *str_.offset(self.length as isize).m() = 0;
        UniquePtrArray::with_ptr(str_)
    }

    pub unsafe fn log(&self, isolate: Ptr<Isolate>) {
        log!(isolate, string_event(c"StackDump".p(), self.buffer));
    }

    /// Getting the message out.
    pub unsafe fn output_to_file(&self, out: Ptr<IOFILE>) {
        // Dump the output to stdout, but make sure to break it up into
        // manageable chunks to avoid losing parts of the output in the OS
        // printing code. This is a problem on Windows in particular; see
        // the v_print() function implementations in platform-win32.cc.
        let mut position: u32 = 0;
        let mut next: u32 = 0;
        while {
            next = position.wrapping_add(2048);
            next
        } < self.length
        {
            let save = *self.buffer.offset(next as isize);
            *self.buffer.offset(next as isize).m() = 0;
            printf_io_file(out, c"%s".p(), rt::va!(self.buffer.offset(position as isize)));
            *self.buffer.offset(next as isize).m() = save;
            position = next;
        }
        printf_io_file(out, c"%s".p(), rt::va!(self.buffer.offset(position as isize)));
    }

    pub unsafe fn to_string(&self, isolate: Ptr<Isolate>) -> DirectHandle<String> {
        DirectHandle::from_handle(
            isolate
                .factory()
                .new_string_from_utf8(string_view::with_value(self.buffer, self.length as usize), AllocationType::Young)
                .to_handle_checked(),
        )
    }

    pub unsafe fn clear_mentioned_object_cache(isolate: Ptr<Isolate>) {
        isolate.set_string_stream_current_security_token(TaggedObject::new());
        if isolate.string_stream_debug_object_cache().is_null() {
            isolate.set_string_stream_debug_object_cache(rt::new_at(
                rt::operator_new(size_of::<VectorHeapObjectHandle>()).cast::<VectorHeapObjectHandle>(),
                VectorHeapObjectHandle::new(),
            ));
        }
        isolate.string_stream_debug_object_cache().clear();
    }

    pub unsafe fn put_string(&self, str_: Tagged<String>) -> bool {
        self.put_string_with_start(str_, 0, str_.length() as i32)
    }

    pub unsafe fn put_string_with_start(&self, str_: Tagged<String>, start: i32, end: i32) -> bool {
        rt::object!(stream = StringCharacterStream::construct(str_, start as u32));
        let mut i = start;
        while i < end && stream.has_more() {
            let mut c = stream.get_next();
            if c >= 127 || c < 32 {
                c = b'?' as u16;
            }
            if !self.put(c as i8) {
                // Output was truncated.
                return false;
            }
            i += 1;
        }
        true
    }

    /// Object printing support.
    pub unsafe fn print_name(&self, name: TaggedObject) {
        if is_string(name) {
            let str_ = cast::<String, Object, _, Tagged<String>>(name);
            if str_.length() > 0 {
                self.put_string(str_);
            } else {
                self.add(string_view::of(c"/* anonymous */"));
            }
        } else {
            self.add_with_args_string_view_tagged(string_view::of(c"%o"), name);
        }
    }

    pub unsafe fn print_using_map(&self, isolate: Ptr<Isolate>, js_object: Tagged<JSObject>) {
        let map = js_object.map();
        if map.is_dictionary_map() {
            return;
        }
        let descs = map.instance_descriptors();
        let range = map.iterate_own_descriptors();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            let details = descs.get_details(i);
            if matches!(details.location(), PropertyLocation::Field) {
                rt::dcheck!(matches!(details.kind(), PropertyKind::Data));
                let key = TaggedObject::from_tagged_impl(descs.get_key(i).base.base);
                if is_string(key) || is_number(key) {
                    let mut len: i32 = 3;
                    if is_string(key) {
                        len = cast::<String, Object, _, Tagged<String>>(key).length() as i32;
                    }
                    while len < 18 {
                        self.put(b' ' as i8);
                        len += 1;
                    }
                    if is_string(key) {
                        self.put_string(cast::<String, Object, _, _>(key));
                    } else {
                        short_print(key, *stdout.p());
                    }
                    self.add(string_view::of(c": "));
                    let index = FieldIndex::for_descriptor(map, i);
                    let value = js_object.raw_fast_property_at(index).base;
                    self.add_with_args_string_view_tagged(string_view::of(c"%o\n"), value);
                }
            }
            begin.inc();
        }
    }

    pub unsafe fn print_fixed_array(&self, array: Tagged<FixedArray>, limit: u32) {
        let mut i: u32 = 0;
        while i < 10 && i < limit {
            'next: {
                let element = array.get(i);
                if is_the_hole_object(element) {
                    break 'next;
                }
                for _ in 1..18i32 {
                    self.put(b' ' as i8);
                }
                self.add_with_args_object(string_view::of(c"%d: %o\n"), i, array.get(i));
            }
            i += 1;
        }
        if limit >= 10 {
            self.add(string_view::of(c"                  ...\n"));
        }
    }

    pub unsafe fn print_byte_array(&self, byte_array: Tagged<ByteArray>) {
        let limit = *Ptr::to(&mut byte_array.ulength()).value_move();
        let mut i: u32 = 0;
        while i < 10 && i < limit {
            let b = byte_array.get(i as i32);
            self.add_with_args_u8(string_view::of(c"             %d: %3d 0x%02x"), i, b, b);
            if b >= b' ' && b <= b'~' {
                self.add_with_args_string_view_u8(string_view::of(c" '%c'"), b);
            } else if b == b'\n' {
                self.add(string_view::of(c" '\n'"));
            } else if b == 13 {
                self.add(string_view::of(c" '\r'"));
            } else if b >= 1 && b <= 26 {
                self.add_with_args(string_view::of(c" ^%c"), b as i32 + b'A' as i32 - 1);
            }
            self.add(string_view::of(c"\n"));
            i += 1;
        }
        if limit >= 10 {
            self.add(string_view::of(c"                  ...\n"));
        }
    }

    /// Mentioned object cache support.
    pub unsafe fn print_mentioned_object_cache(&self, isolate: Ptr<Isolate>) {
        if matches!(self.object_print_mode, ObjectPrintMode::PrintObjectConcise) {
            return;
        }
        let debug_object_cache = isolate.string_stream_debug_object_cache();
        self.add(string_view::of(c"-- ObjectCacheKey --\n\n"));
        let mut i: usize = 0;
        while i < debug_object_cache.size() {
            let printee = (*debug_object_cache.index_mut(i)).deref_heap_object();
            self.add_with_args_void_string_view(
                string_view::of(c" #%d# %p: "),
                i as i32,
                Ptr::new(printee.base.ptr() as *mut rt::c_void),
            );
            tagged_impl::short_print_string_stream(printee.base, self.p());
            self.add(string_view::of(c"\n"));
            if is_js_object_heap_object(printee) {
                if is_js_primitive_wrapper_heap_object(printee) {
                    self.add_with_args_string_view_tagged(
                        string_view::of(c"           value(): %o\n"),
                        cast::<JSPrimitiveWrapper, HeapObject, _, Tagged<JSPrimitiveWrapper>>(printee).value(),
                    );
                }
                self.print_using_map(isolate, cast::<JSObject, HeapObject, _, _>(printee));
                if is_js_array_heap_object(printee) {
                    let array = cast::<JSArray, HeapObject, _, Tagged<JSArray>>(printee);
                    if array.has_object_elements() {
                        let mut limit = *Ptr::to(
                            &mut cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(array.elements()).ulength(),
                        )
                        .value_move();
                        let length: u32 = rt::f64_to_u32(Object::number_value(
                            cast::<JSArray, JSArray, _, Tagged<JSArray>>(array).length(),
                        ));
                        if length < limit {
                            limit = length;
                        }
                        self.print_fixed_array(cast::<FixedArray, FixedArrayBase, _, _>(array.elements()), limit);
                    }
                }
            } else if is_byte_array_heap_object(printee) {
                self.print_byte_array(cast::<ByteArray, HeapObject, _, _>(printee));
            } else if is_fixed_array_heap_object(printee) {
                let mut limit = *Ptr::to(&mut cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(printee).ulength())
                    .value_move();
                self.print_fixed_array(cast::<FixedArray, HeapObject, _, _>(printee), limit);
            }
            i += 1;
        }
    }

    pub unsafe fn print_security_token_if_changed(&self, isolate: Ptr<Isolate>, fun: Tagged<JSFunction>) {
        let token = fun.native_context().security_token();
        // Use safe_equals because the cached token might be a stale pointer.
        if token.safe_equals(isolate.string_stream_current_security_token().base) {
            self.add_with_args_string_view_tagged(string_view::of(c"Security context: %o\n"), token);
            isolate.set_string_stream_current_security_token(token);
        }
    }

    pub unsafe fn print_function(&self, isolate: Ptr<Isolate>, fun: Tagged<JSFunction>, receiver: TaggedObject) {
        self.print_prototype(isolate, fun, receiver);
    }

    pub unsafe fn print_prototype(&self, isolate: Ptr<Isolate>, fun: Tagged<JSFunction>, receiver: TaggedObject) {
        let mut name = TaggedObject::from_tagged_impl(fun.shared().name().base.base);
        let mut print_name = false;
        rt::dcheck!(!is_the_hole_object(receiver));
        if is_null_or_undefined(receiver)
            || is_tdz_hole_object(receiver)
            || is_js_proxy(receiver)
            || is_wasm_object(receiver)
        {
            print_name = true;
        } else if !isolate.context().base.is_null() {
            if !is_js_object(receiver) {
                receiver.assign(Object::get_prototype_chain_root_map(receiver, isolate).prototype().base.base);
            }
            rt::local!(
                iter = PrototypeIterator::construct_tagged(
                    isolate,
                    Tagged::from_tagged(cast::<JSObject, Object, _, Tagged<JSObject>>(receiver)),
                    WhereToStart::StartAtReceiver,
                    WhereToEnd::END_AT_NULL
                )
            );
            while !iter.is_at_end() {
                if !is_js_object_heap_object(iter.get_current::<JSPrototype, TaggedUnion<JSPrototype>>().base) {
                    break;
                }
                let key = iter
                    .get_current::<JSObject, Tagged<JSObject>>()
                    .slow_reverse_lookup(TaggedObject::from_tagged_impl(fun.base.base));
                if !is_undefined_object(key) {
                    if !is_string(name)
                        || !is_string(key)
                        || !cast::<String, Object, _, Tagged<String>>(name).equals(cast::<String, Object, _, _>(key))
                    {
                        print_name = true;
                    }
                    if is_string(name) && cast::<String, Object, _, Tagged<String>>(name).length() == 0 {
                        print_name = false;
                    }
                    name = key;
                    break;
                }
                iter.advance();
            }
        }
        self.print_name(name);
        // Also known as - if the name in the function doesn't match the name under
        // which it was looked up.
        if print_name {
            self.add(string_view::of(c"(aka "));
            self.print_name(TaggedObject::from_tagged_impl(fun.shared().name().base.base));
            self.put(b')' as i8);
        }
    }
}

impl HeapStringAllocator {
    pub unsafe fn grow(&self, bytes: Ptr<u32>) -> Ptr<i8> {
        let new_bytes = (*bytes).wrapping_mul(2);
        // Check for overflow.
        if new_bytes <= *bytes {
            return self.space;
        }
        let new_space = new_array::<i8>(new_bytes as usize);
        if new_space.is_null() {
            return self.space;
        }
        mem_copy(new_space.cast(), self.space.cast(), *bytes as usize);
        *bytes.m() = new_bytes;
        delete_array(self.space);
        self.m().space = new_space;
        new_space
    }
}
