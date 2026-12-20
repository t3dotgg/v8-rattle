// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/string-stream.cc, src/strings/string-stream.h

use crate::imports::stdout;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::traits::{isinf_f64, isnan_f64};
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::span::span_i8;
use crate::lib::string_view::string_view;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::SmallVector_i8_128;
use crate::src::base::strings::SNPrintF;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::Vector_const_u16;
use crate::src::common::globals::{allocation_type, kStartAtReceiver};
use crate::src::copies::base::logging::CmpLEImpl_u32_u32;
use crate::src::copies::lib::__vector::vector::vector_Handle_HeapObject;
use crate::src::copies::lib::array::{array_i8_20, array_i8_24, array_i8_28};
use crate::src::copies::lib::span::span_const_FmtElm;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle_String_, handle_HeapObject};
use crate::src::heap::factory::Factory;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::casting::{
    Cast_4cba, Cast_ByteArray_HeapObject_Tagged, Cast_FixedArray_FixedArrayBase_Tagged,
    Cast_FixedArray_HeapObject_Tagged, Cast_HeapObject_Object_Tagged, Cast_JSArray_HeapObject_Tagged,
    Cast_JSArray_JSArray_Tagged, Cast_JSObject_HeapObject_Tagged, Cast_JSObject_Object_Tagged,
    Cast_String__Object_Tagged,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::PrimitiveArrayBase_ByteArray_u8;
use crate::src::objects::heap_object::{
    HeapObject, IsByteArray_Tagged_HeapObject, IsFixedArray_Tagged_HeapObject, IsJSArray_Tagged_HeapObject, IsJSObject,
    IsJSObject_Tagged_HeapObject, IsJSPrimitiveWrapper_Tagged_HeapObject, IsJSProxy, IsOddball, IsString, IsWasmObject,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSPrimitiveWrapper};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::{IsHeapObject, IsNumber};
use crate::src::objects::objects::{Object, ShortPrint_StringStream_ptr, ShortPrint__IO_FILE_ptr};
use crate::src::objects::oddball_predicates::{IsAnyHole, IsNullOrUndefined, IsTdzHole, IsTheHole, IsUndefined};
use crate::src::objects::property_details::property_location;
use crate::src::objects::prototype::PrototypeIterator;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{StringCharacterStream, String_};
use crate::src::objects::tagged::{
    Tagged_ByteArray, Tagged_FixedArray, Tagged_HeapObject, Tagged_JSAny, Tagged_JSFunction, Tagged_JSObject,
    Tagged_JSReceiver, Tagged_Map, Tagged_Name, Tagged_Object, Tagged_String_,
};
use crate::src::objects::tagged_impl::ShortPrint_1_usize_StringStream_ptr;
use crate::src::utils::allocation::{DeleteArray_i8, NewArray_i8};
use crate::src::utils::memcopy::MemCopy;
use crate::src::utils::utils::PrintF__IO_FILE_ptr;

pub const kMentionedObjectCacheMaxSize: i32 = 256;

impl HeapStringAllocator {
    pub unsafe fn allocate(this: *mut Self, bytes: u32) -> *mut i8 {
        (*this).space_ = NewArray_i8(bytes as usize);
        (*this).space_
    }
}

impl FixedStringAllocator {
    pub unsafe fn allocate(this: *mut Self, bytes: u32) -> *mut i8 {
        let _cmp = CmpLEImpl_u32_u32(bytes, (*this).length_);
        rt::check!(_cmp, V8_Fatal, c"bytes <= length_");
        (*this).buffer_
    }

    pub unsafe fn grow(this: *mut Self, old: *mut u32) -> *mut i8 {
        *old = (*this).length_;
        (*this).buffer_
    }
}

impl StringStream {
    pub unsafe fn Put(this: *mut Self, c: i8) -> bool {
        if Self::full(this) {
            return false;
        }
        // Since the trailing '\0' is not accounted for in length_ fullness is
        // indicated by a difference of 1 between length_ and capacity_. Thus when
        // reaching a difference of 2 we need to grow the buffer.
        if (*this).length_ == (*this).capacity_.wrapping_sub(2) {
            let mut new_capacity = (*this).capacity_;
            let new_buffer: *mut i8 = ((**((*this).allocator_ as *const *const StringAllocator_vtable)).grow)(
                (*this).allocator_,
                &raw mut new_capacity,
            );
            if new_capacity > (*this).capacity_ {
                (*this).capacity_ = new_capacity;
                (*this).buffer_ = new_buffer;
            } else {
                (*this).length_ = (*this).capacity_.wrapping_sub(1);
                *(*this).buffer_.offset((*this).length_.wrapping_sub(4) as isize) = b'.' as i8;
                *(*this).buffer_.offset((*this).length_.wrapping_sub(3) as isize) = b'.' as i8;
                *(*this).buffer_.offset((*this).length_.wrapping_sub(2) as isize) = b'.' as i8;
                *(*this).buffer_.offset((*this).length_.wrapping_sub(1) as isize) = b'\n' as i8;
                *(*this).buffer_.offset((*this).length_ as isize) = 0;
                return false;
            }
        }
        *(*this).buffer_.offset((*this).length_ as isize) = c;
        *(*this).buffer_.offset((*this).length_.wrapping_add(1) as isize) = 0;
        (*this).length_ = (*this).length_.wrapping_add(1);
        true
    }
}

// A control character is one that configures a format element.  For
// instance, in %.5s, .5 are control characters.
pub unsafe fn IsControlChar(c: i8) -> bool {
    match c as u8 {
        b'0' | b'1' | b'2' | b'3' | b'4' | b'5' | b'6' | b'7' | b'8' | b'9' | b'.' | b'-' => true,
        _ => false,
    }
}

impl StringStream {
    pub unsafe fn Add_span_const_FmtElm(this: *mut Self, format: string_view, elms: span_const_FmtElm) {
        // If we already ran out of space then return immediately.
        if Self::full(this) {
            return;
        }
        let mut offset: usize = 0;
        let mut elm: usize = 0;
        while offset < format.length() {
            if *format.__Cr_op_index_usize_const_fff00(offset) as u8 != b'%' || elm == elms.size() {
                Self::Put(this, *format.__Cr_op_index_usize_const_fff00(offset));
                offset = offset.wrapping_add(1);
                continue;
            }
            // Read this formatting directive into a temporary buffer
            rt::large!(temp, array_i8_24);
            let mut format_length: i32 = 0;
            // Skip over the whole control character sequence until the
            // format element type
            *array_i8_24::op_index(temp, {
                let v_1 = format_length;
                format_length = v_1.wrapping_add(1);
                v_1
            } as usize) = *format.__Cr_op_index_usize_const_fff00(offset);
            offset = offset.wrapping_add(1);
            while offset < format.length() && IsControlChar(*format.__Cr_op_index_usize_const_fff00(offset)) {
                *array_i8_24::op_index(temp, {
                    let v_2 = format_length;
                    format_length = v_2.wrapping_add(1);
                    v_2
                } as usize) = *format.__Cr_op_index_usize_const_fff00(offset);
                offset = offset.wrapping_add(1);
            }
            if offset >= format.length() {
                return;
            }
            let type_ = *format.__Cr_op_index_usize_const_fff00(offset);
            let v_3 = format_length;
            format_length = v_3.wrapping_add(1);
            *array_i8_24::op_index(temp, v_3 as usize) = type_;
            *array_i8_24::op_index(temp, format_length as usize) = 0;
            offset = offset.wrapping_add(1);
            let mut current = *elms.op_index(elm);
            elm = elm.wrapping_add(1);
            match type_ as u8 {
                b's' => {
                    let value = *current.data_.u_c_str_();
                    Self::Add(this, string_view::__Cr_new_i8_ptr_1bb49(value));
                }
                b'w' => {
                    let value = **current.data_.u_lc_str_();
                    let mut i: i32 = 0;
                    while i < value.length() {
                        Self::Put(this, *value.op_index(i as usize) as i8);
                        i = i.wrapping_add(1);
                    }
                }
                b'o' => {
                    let obj = Tagged_Object::new_usize(*current.data_.u_obj_());
                    Self::PrintObject(this, obj);
                }
                b'k' => {
                    let value = *current.data_.u_int_();
                    if 0x20 <= value && value <= 0x7F {
                        Self::Put(this, value as i8);
                    } else if value <= 0xFF {
                        Self::Add_i32(this, string_view { __data_: c"\\x%02x".as_ptr(), __size_: 6 }, value);
                    } else {
                        Self::Add_i32(this, string_view { __data_: c"\\u%04x".as_ptr(), __size_: 6 }, value);
                    }
                }
                b'i' | b'd' | b'u' | b'x' | b'c' | b'X' => {
                    let value = *current.data_.u_int_();
                    rt::large!(formatted, array_i8_24);
                    let length = SNPrintF(span_i8::new_i8_24(formatted), array_i8_24::data(temp), rt::va!(value));
                    Self::Add(this, string_view::new_i8_ptr_usize(array_i8_24::data(formatted), length as usize));
                }
                b'f' | b'g' | b'G' | b'e' | b'E' => {
                    let value = current.data_.u_double_;
                    if isinf_f64(value) {
                        Self::Add(
                            this,
                            string_view::__Cr_new_i8_ptr_1bb49(if value < 0.0 {
                                c"-inf".as_ptr()
                            } else {
                                c"inf".as_ptr()
                            }),
                        );
                    } else if isnan_f64(value) {
                        Self::Add(this, string_view { __data_: c"nan".as_ptr(), __size_: 3 });
                    } else {
                        rt::large!(formatted, array_i8_28);
                        SNPrintF(span_i8::new_i8_28(formatted), array_i8_24::data(temp), rt::va!(value));
                        Self::Add(this, string_view::__Cr_new_i8_ptr_1bb49(array_i8_28::data(formatted)));
                    }
                }
                b'p' => {
                    let value = *current.data_.u_pointer_();
                    rt::large!(formatted, array_i8_20);
                    SNPrintF(span_i8::new_i8_20(formatted), array_i8_24::data(temp), rt::va!(value));
                    Self::Add(this, string_view::__Cr_new_i8_ptr_1bb49(array_i8_20::data(formatted)));
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
    }

    pub unsafe fn PrintObject(this: *mut Self, o: Tagged_Object) {
        ShortPrint_StringStream_ptr(o, this);
        if IsString(o) {
            if String_::length(Cast_String__Object_Tagged(o, SourceLocation::CurrentIfDebug()).op_arrow())
                <= String_::kMaxShortPrintLength
            {
                return;
            }
        } else if IsAnyHole(o) || IsNumber(o) || IsOddball(o) {
            return;
        }
        if IsHeapObject(o) && (*this).object_print_mode_ as i32 == Self::kPrintObjectVerbose as i32 {
            // TODO(delphick): Consider whether we can get the isolate without using
            // TLS.
            let isolate = Isolate::Current();
            let debug_object_cache = Isolate::string_stream_debug_object_cache(isolate);
            let mut i: usize = 0;
            while i < vector_Handle_HeapObject::size(debug_object_cache) {
                if (*vector_Handle_HeapObject::op_index(debug_object_cache, i)).op_deref().base.op_eq_1_usize(o.base) {
                    Self::Add_i32(this, string_view { __data_: c"#%d#".as_ptr(), __size_: 4 }, i as i32);
                    return;
                }
                i = i.wrapping_add(1);
            }
            if vector_Handle_HeapObject::size(debug_object_cache) < kMentionedObjectCacheMaxSize as usize {
                Self::Add_i32(
                    this,
                    string_view { __data_: c"#%d#".as_ptr(), __size_: 4 },
                    vector_Handle_HeapObject::size(debug_object_cache) as i32,
                );
                vector_Handle_HeapObject::__Cr_push_back_Handle_HeapObject_ref_334d8(
                    debug_object_cache,
                    &mut handle_HeapObject(Cast_HeapObject_Object_Tagged(o, SourceLocation::CurrentIfDebug()), isolate),
                );
            } else {
                Self::Add_Tagged_Object(this, string_view { __data_: c"@%p".as_ptr(), __size_: 3 }, o);
            }
        }
    }

    pub unsafe fn ToCString(this: *const Self) -> unique_ptr_i8_array {
        let str_ = NewArray_i8((*this).length_.wrapping_add(1) as usize);
        MemCopy(str_ as *mut rt::c_void, (*this).buffer_ as *const rt::c_void, (*this).length_ as usize);
        *str_.offset((*this).length_ as isize) = 0;
        unique_ptr_i8_array::new_i8_ptr_496f(str_)
    }

    pub unsafe fn Log(this: *mut Self, isolate: *mut Isolate) {
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::StringEvent(Isolate::v8_file_logger(isolate), c"StackDump".as_ptr(), (*this).buffer_);
        }
    }

    pub unsafe fn OutputToFile(this: *mut Self, out: *mut _IO_FILE) {
        // Dump the output to stdout, but make sure to break it up into
        // manageable chunks to avoid losing parts of the output in the OS
        // printing code. This is a problem on Windows in particular; see
        // the VPrint() function implementations in platform-win32.cc.
        let mut position: u32 = 0;
        let mut next: u32 = 0;
        while {
            next = position.wrapping_add(2048);
            next
        } < (*this).length_
        {
            let save = *(*this).buffer_.offset(next as isize);
            *(*this).buffer_.offset(next as isize) = 0;
            PrintF__IO_FILE_ptr(out, c"%s".as_ptr(), rt::va!((*this).buffer_.offset(position as isize)));
            *(*this).buffer_.offset(next as isize) = save;
            position = next;
        }
        PrintF__IO_FILE_ptr(out, c"%s".as_ptr(), rt::va!((*this).buffer_.offset(position as isize)));
    }

    pub unsafe fn ToString(this: *mut Self, isolate: *mut Isolate) -> DirectHandle_String_ {
        DirectHandle_String_::new_String_(
            Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                string_view::new_i8_ptr_usize((*this).buffer_, (*this).length_ as usize),
                allocation_type::kYoung,
            )
            .ToHandleChecked(),
        )
    }

    pub unsafe fn ClearMentionedObjectCache(isolate: *mut Isolate) {
        Isolate::set_string_stream_current_security_token(isolate, Tagged_Object::new());
        if Isolate::string_stream_debug_object_cache(isolate).is_null() {
            Isolate::set_string_stream_debug_object_cache(
                isolate,
                rt::new_at(
                    rt::operator_new(size_of::<vector_Handle_HeapObject>()) as *mut vector_Handle_HeapObject,
                    vector_Handle_HeapObject::new(),
                ),
            );
        }
        vector_Handle_HeapObject::clear(Isolate::string_stream_debug_object_cache(isolate));
    }

    pub unsafe fn Put_Tagged_String_(this: *mut Self, str_: Tagged_String_) -> bool {
        Self::Put_Tagged_String__i32_i32(this, str_, 0, String_::length(str_.op_arrow()) as i32)
    }

    pub unsafe fn Put_Tagged_String__i32_i32(this: *mut Self, str_: Tagged_String_, start: i32, end: i32) -> bool {
        rt::large!(stream, StringCharacterStream);
        StringCharacterStream::ctor(stream, str_, start as u32);
        let _stream = rt::guard(stream);
        let mut i = start;
        while i < end && StringCharacterStream::HasMore(stream) {
            let mut c = StringCharacterStream::GetNext(stream);
            if c >= 127 || c < 32 {
                c = b'?' as u16;
            }
            if !Self::Put(this, c as i8) {
                return false;
            }
            i = i.wrapping_add(1);
        }
        true
    }

    pub unsafe fn PrintName(this: *mut Self, name: Tagged_Object) {
        if IsString(name) {
            let str_ = Cast_String__Object_Tagged(name, SourceLocation::CurrentIfDebug());
            if String_::length(str_.op_arrow()) > 0 {
                Self::Put_Tagged_String_(this, str_);
            } else {
                Self::Add(this, string_view { __data_: c"/* anonymous */".as_ptr(), __size_: 15 });
            }
        } else {
            Self::Add_Tagged_Object(this, string_view { __data_: c"%o".as_ptr(), __size_: 2 }, name);
        }
    }

    pub unsafe fn PrintUsingMap(this: *mut Self, isolate: *mut Isolate, js_object: Tagged_JSObject) {
        let map = HeapObject::map(&raw const (*js_object.op_arrow()).base.base);
        if Map::is_dictionary_map(map.op_arrow()) {
            return;
        }
        let descs = Map::instance_descriptors(map.op_arrow());
        let mut range_1 = Map::IterateOwnDescriptors(map.op_arrow());
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let details = DescriptorArray::GetDetails(descs.op_arrow(), i);
            if details.location() == property_location::kField {
                let key = Tagged_Object::new_TaggedImpl_1_usize(DescriptorArray::GetKey(descs.op_arrow(), i).base.base);
                if IsString(key) || IsNumber(key) {
                    let mut len: i32 = 3;
                    if IsString(key) {
                        len = String_::length(
                            Cast_String__Object_Tagged(key, SourceLocation::CurrentIfDebug()).op_arrow(),
                        ) as i32;
                    }
                    while len < 18 {
                        Self::Put(this, b' ' as i8);
                        len = len.wrapping_add(1);
                    }
                    if IsString(key) {
                        Self::Put_Tagged_String_(
                            this,
                            Cast_String__Object_Tagged(key, SourceLocation::CurrentIfDebug()),
                        );
                    } else {
                        ShortPrint__IO_FILE_ptr(key, *stdout.p());
                    }
                    Self::Add(this, string_view { __data_: c": ".as_ptr(), __size_: 2 });
                    let index = FieldIndex::ForDescriptor(map, i);
                    let value = JSObject::RawFastPropertyAt(js_object.op_arrow(), index).base;
                    Self::Add_Tagged_Object(this, string_view { __data_: c"%o\n".as_ptr(), __size_: 3 }, value);
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn PrintFixedArray(this: *mut Self, array: Tagged_FixedArray, limit: u32) {
        let mut i: u32 = 0;
        while i < 10 && i < limit {
            'next: {
                let element = TaggedArrayBase_FixedArray_Object::get(
                    array.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                );
                if IsTheHole(element) {
                    break 'next;
                }
                for _ in 1..18i32 {
                    Self::Put(this, b' ' as i8);
                }
                Self::Add_u32_Tagged_Object(
                    this,
                    string_view { __data_: c"%d: %o\n".as_ptr(), __size_: 7 },
                    i,
                    TaggedArrayBase_FixedArray_Object::get(
                        array.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                );
            }
            i = i.wrapping_add(1);
        }
        if limit >= 10 {
            Self::Add(this, string_view { __data_: c"                  ...\n".as_ptr(), __size_: 22 });
        }
    }

    pub unsafe fn PrintByteArray(this: *mut Self, byte_array: Tagged_ByteArray) {
        let limit = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*byte_array.op_arrow()).base.base,
        ));
        let mut i: u32 = 0;
        while i < 10 && i < limit {
            let b = PrimitiveArrayBase_ByteArray_u8::get(
                byte_array.op_arrow() as *const PrimitiveArrayBase_ByteArray_u8,
                i as i32,
            );
            Self::Add_u32_u8_u8(
                this,
                string_view { __data_: c"             %d: %3d 0x%02x".as_ptr(), __size_: 27 },
                i,
                b,
                b,
            );
            if b >= b' ' && b <= b'~' {
                Self::Add_u8(this, string_view { __data_: c" '%c'".as_ptr(), __size_: 5 }, b);
            } else if b == b'\n' {
                Self::Add(this, string_view { __data_: c" '\n'".as_ptr(), __size_: 4 });
            } else if b == 13 {
                Self::Add(this, string_view { __data_: c" '\r'".as_ptr(), __size_: 4 });
            } else if b >= 1 && b <= 26 {
                Self::Add_i32(
                    this,
                    string_view { __data_: c" ^%c".as_ptr(), __size_: 4 },
                    (b as i32).wrapping_add(b'A' as i32).wrapping_sub(1),
                );
            }
            Self::Add(this, string_view { __data_: c"\n".as_ptr(), __size_: 1 });
            i = i.wrapping_add(1);
        }
        if limit >= 10 {
            Self::Add(this, string_view { __data_: c"                  ...\n".as_ptr(), __size_: 22 });
        }
    }

    pub unsafe fn PrintMentionedObjectCache(this: *mut Self, isolate: *mut Isolate) {
        if (*this).object_print_mode_ as i32 == Self::kPrintObjectConcise as i32 {
            return;
        }
        let debug_object_cache = Isolate::string_stream_debug_object_cache(isolate);
        Self::Add(this, string_view { __data_: c"-- ObjectCacheKey --\n\n".as_ptr(), __size_: 22 });
        let mut i: usize = 0;
        while i < vector_Handle_HeapObject::size(debug_object_cache) {
            let printee: Tagged_HeapObject = (*vector_Handle_HeapObject::op_index(debug_object_cache, i)).op_deref();
            Self::Add_i32_void_ptr(
                this,
                string_view { __data_: c" #%d# %p: ".as_ptr(), __size_: 10 },
                i as i32,
                printee.base.ptr() as *mut rt::c_void,
            );
            ShortPrint_1_usize_StringStream_ptr(printee.base, this);
            Self::Add(this, string_view { __data_: c"\n".as_ptr(), __size_: 1 });
            if IsJSObject_Tagged_HeapObject(printee) {
                if IsJSPrimitiveWrapper_Tagged_HeapObject(printee) {
                    Self::Add_Tagged_JSAny(
                        this,
                        string_view { __data_: c"           value(): %o\n".as_ptr(), __size_: 23 },
                        JSPrimitiveWrapper::value(Cast_4cba(printee, SourceLocation::CurrentIfDebug()).op_arrow()),
                    );
                }
                Self::PrintUsingMap(
                    this,
                    isolate,
                    Cast_JSObject_HeapObject_Tagged(printee, SourceLocation::CurrentIfDebug()),
                );
                if IsJSArray_Tagged_HeapObject(printee) {
                    let array = Cast_JSArray_HeapObject_Tagged(printee, SourceLocation::CurrentIfDebug());
                    if JSObject::HasObjectElements(array.op_arrow() as *const JSObject) {
                        let mut limit = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                            &raw const (*Cast_FixedArray_FixedArrayBase_Tagged(
                                JSObject::elements(array.op_arrow() as *const JSObject),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow())
                            .base
                            .base,
                        ));
                        let length: u32 = rt::f64_to_u32(Object::NumberValue_Tagged_Number(JSArray::length(
                            Cast_JSArray_JSArray_Tagged(array, SourceLocation::CurrentIfDebug()).op_arrow(),
                        )));
                        if length < limit {
                            limit = length;
                        }
                        Self::PrintFixedArray(
                            this,
                            Cast_FixedArray_FixedArrayBase_Tagged(
                                JSObject::elements(array.op_arrow() as *const JSObject),
                                SourceLocation::CurrentIfDebug(),
                            ),
                            limit,
                        );
                    }
                }
            } else if IsByteArray_Tagged_HeapObject(printee) {
                Self::PrintByteArray(this, Cast_ByteArray_HeapObject_Tagged(printee, SourceLocation::CurrentIfDebug()));
            } else if IsFixedArray_Tagged_HeapObject(printee) {
                let mut limit = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*Cast_FixedArray_HeapObject_Tagged(printee, SourceLocation::CurrentIfDebug())
                        .op_arrow())
                    .base
                    .base,
                ));
                Self::PrintFixedArray(
                    this,
                    Cast_FixedArray_HeapObject_Tagged(printee, SourceLocation::CurrentIfDebug()),
                    limit,
                );
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn PrintSecurityTokenIfChanged(this: *mut Self, isolate: *mut Isolate, fun: Tagged_JSFunction) {
        let token = Context::security_token(JSFunction::native_context(fun.op_arrow()).op_arrow() as *const Context);
        // Use SafeEquals because the cached token might be a stale pointer.
        if token.base.SafeEquals_1(Isolate::string_stream_current_security_token(isolate).base) {
            Self::Add_Tagged_Object(
                this,
                string_view { __data_: c"Security context: %o\n".as_ptr(), __size_: 21 },
                token,
            );
            Isolate::set_string_stream_current_security_token(isolate, token);
        }
    }

    pub unsafe fn PrintFunction(
        this: *mut Self,
        isolate: *mut Isolate,
        fun: Tagged_JSFunction,
        receiver: Tagged_Object,
    ) {
        Self::PrintPrototype(this, isolate, fun, receiver);
    }

    pub unsafe fn PrintPrototype(
        this: *mut Self,
        isolate: *mut Isolate,
        fun: Tagged_JSFunction,
        mut receiver: Tagged_Object,
    ) {
        let mut name = Tagged_Object::new_TaggedImpl_1_usize(
            SharedFunctionInfo::Name(JSFunction::shared(fun.op_arrow()).op_arrow()).base.base,
        );
        let mut print_name: bool = false;
        if IsNullOrUndefined(receiver) || IsTdzHole(receiver) || IsJSProxy(receiver) || IsWasmObject(receiver) {
            print_name = true;
        } else if !Isolate::context(isolate).base.is_null() {
            if !IsJSObject(receiver) {
                Tagged_Object::op_assign(
                    &raw mut receiver,
                    Map::prototype(Object::GetPrototypeChainRootMap(receiver, isolate).op_arrow()).base.base,
                );
            }
            {
                let mut iter = rt::room!(PrototypeIterator);
                PrototypeIterator::ctor(
                    &raw mut iter,
                    isolate,
                    Tagged_JSReceiver::new_JSObject(Cast_JSObject_Object_Tagged(
                        receiver,
                        SourceLocation::CurrentIfDebug(),
                    )),
                    kStartAtReceiver,
                    PrototypeIterator::END_AT_NULL,
                );
                while !PrototypeIterator::IsAtEnd(&raw const iter) {
                    if !IsJSObject_Tagged_HeapObject(PrototypeIterator::GetCurrent_JSPrototype(&raw const iter).base) {
                        break;
                    }
                    let key = JSObject::SlowReverseLookup(
                        PrototypeIterator::GetCurrent_JSObject(&raw const iter).op_arrow(),
                        Tagged_Object::new_TaggedImpl_1_usize(fun.base.base),
                    );
                    if !IsUndefined(key) {
                        if !IsString(name)
                            || !IsString(key)
                            || !String_::Equals(
                                Cast_String__Object_Tagged(name, SourceLocation::CurrentIfDebug()).op_arrow(),
                                Cast_String__Object_Tagged(key, SourceLocation::CurrentIfDebug()),
                            )
                        {
                            print_name = true;
                        }
                        if IsString(name)
                            && String_::length(
                                Cast_String__Object_Tagged(name, SourceLocation::CurrentIfDebug()).op_arrow(),
                            ) == 0
                        {
                            print_name = false;
                        }
                        name = key;
                        break;
                    }
                    PrototypeIterator::Advance(&raw mut iter);
                }
            }
        }
        Self::PrintName(this, name);
        // Also known as - if the name in the function doesn't match the name under
        // which it was looked up.
        if print_name {
            Self::Add(this, string_view { __data_: c"(aka ".as_ptr(), __size_: 5 });
            Self::PrintName(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(
                    SharedFunctionInfo::Name(JSFunction::shared(fun.op_arrow()).op_arrow()).base.base,
                ),
            );
            Self::Put(this, b')' as i8);
        }
    }
}

impl HeapStringAllocator {
    pub unsafe fn grow(this: *mut Self, bytes: *mut u32) -> *mut i8 {
        let new_bytes: u32 = (*bytes).wrapping_mul(2);
        // Check for overflow.
        if new_bytes <= *bytes {
            return (*this).space_;
        }
        let new_space = NewArray_i8(new_bytes as usize);
        if new_space.is_null() {
            return (*this).space_;
        }
        MemCopy(new_space as *mut rt::c_void, (*this).space_ as *const rt::c_void, *bytes as usize);
        *bytes = new_bytes;
        DeleteArray_i8((*this).space_);
        (*this).space_ = new_space;
        new_space
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringAllocator_vtable {
    pub destroy: unsafe fn(*mut StringAllocator),
    pub delete: unsafe fn(*mut StringAllocator),
    pub allocate: unsafe fn(*mut StringAllocator, u32) -> *mut i8,
    pub grow: unsafe fn(*mut StringAllocator, *mut u32) -> *mut i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringAllocator {
    pub vptr: *const rt::Table,
}

pub static StringAllocator_VTABLE: rt::Const<(rt::VTable<StringAllocator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringAllocator_vtable {
        destroy: StringAllocator::dtor,
        delete: |p0| unsafe {
            StringAllocator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        allocate: |p0, p1| rt::pure_virtual(),
        grow: |p0, p1| rt::pure_virtual(),
    },
},));

impl StringAllocator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const StringAllocator_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

// Normal allocator uses new[] and delete[].
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStringAllocator {
    pub base: StringAllocator,
    pub space_: *mut i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStringAllocator_vtable {
    pub destroy: unsafe fn(*mut HeapStringAllocator),
    pub delete: unsafe fn(*mut HeapStringAllocator),
    pub allocate: unsafe fn(*mut HeapStringAllocator, u32) -> *mut i8,
    pub grow: unsafe fn(*mut HeapStringAllocator, *mut u32) -> *mut i8,
}

impl rt::Destroy for HeapStringAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut HeapStringAllocator) { HeapStringAllocator::dtor(this) }
}

pub static HeapStringAllocator_VTABLE: rt::Const<(rt::VTable<HeapStringAllocator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapStringAllocator_vtable {
            destroy: HeapStringAllocator::dtor,
            delete: |p0| unsafe {
                HeapStringAllocator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            allocate: HeapStringAllocator::allocate,
            grow: HeapStringAllocator::grow,
        },
    },));

impl HeapStringAllocator {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: StringAllocator::new(), space_: std::ptr::null_mut::<i8>() };
        this.base.vptr = &raw const HeapStringAllocator_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DeleteArray_i8((*this).space_);
        StringAllocator::dtor(this as *mut StringAllocator);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedStringAllocator {
    pub base: StringAllocator,
    pub buffer_: *mut i8,
    pub length_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedStringAllocator_vtable {
    pub destroy: unsafe fn(*mut FixedStringAllocator),
    pub delete: unsafe fn(*mut FixedStringAllocator),
    pub allocate: unsafe fn(*mut FixedStringAllocator, u32) -> *mut i8,
    pub grow: unsafe fn(*mut FixedStringAllocator, *mut u32) -> *mut i8,
}

pub static FixedStringAllocator_VTABLE: rt::Const<(rt::VTable<FixedStringAllocator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixedStringAllocator_vtable {
            destroy: FixedStringAllocator::dtor,
            delete: |p0| unsafe {
                FixedStringAllocator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            allocate: FixedStringAllocator::allocate,
            grow: FixedStringAllocator::grow,
        },
    },));

impl FixedStringAllocator {
    #[inline]
    pub unsafe fn new(buffer: *mut i8, length: u32) -> Self {
        let mut this = Self { base: StringAllocator::new(), buffer_: buffer, length_: length };
        this.base.vptr = &raw const FixedStringAllocator_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringAllocator::dtor(this as *mut StringAllocator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallStringOptimizedAllocator_128 {
    pub base: StringAllocator,
    pub vector_: *mut SmallVector_i8_128,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallStringOptimizedAllocator_128_vtable {
    pub destroy: unsafe fn(*mut SmallStringOptimizedAllocator_128),
    pub delete: unsafe fn(*mut SmallStringOptimizedAllocator_128),
    pub allocate: unsafe fn(*mut SmallStringOptimizedAllocator_128, u32) -> *mut i8,
    pub grow: unsafe fn(*mut SmallStringOptimizedAllocator_128, *mut u32) -> *mut i8,
}

pub static SmallStringOptimizedAllocator_128_VTABLE: rt::Const<
    (rt::VTable<SmallStringOptimizedAllocator_128_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmallStringOptimizedAllocator_128_vtable {
        destroy: SmallStringOptimizedAllocator_128::dtor,
        delete: |p0| unsafe {
            SmallStringOptimizedAllocator_128::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        allocate: SmallStringOptimizedAllocator_128::allocate,
        grow: SmallStringOptimizedAllocator_128::grow,
    },
},));

impl SmallStringOptimizedAllocator_128 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringAllocator::dtor(this as *mut StringAllocator); }

    #[inline]
    pub unsafe fn new(vector: *mut SmallVector_i8_128) -> Self {
        let mut this = Self { base: StringAllocator::new(), vector_: vector };
        this.base.vptr = &raw const SmallStringOptimizedAllocator_128_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, bytes: u32) -> *mut i8 {
        SmallVector_i8_128::resize((*this).vector_, bytes as usize);
        SmallVector_i8_128::data((*this).vector_)
    }

    #[inline]
    pub unsafe fn grow(this: *mut Self, bytes: *mut u32) -> *mut i8 {
        let new_bytes: u32 = (*bytes).wrapping_mul(2);
        // Check for overflow.
        if new_bytes <= *bytes {
            return SmallVector_i8_128::data((*this).vector_);
        }
        SmallVector_i8_128::resize((*this).vector_, new_bytes as usize);
        *bytes = new_bytes;
        SmallVector_i8_128::data((*this).vector_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringStream {
    pub allocator_: *mut StringAllocator,
    pub object_print_mode_: StringStream_ObjectPrintMode,
    pub capacity_: u32,
    pub length_: u32,
    pub buffer_: *mut i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringStream_FmtElm {
    pub data_: StringStream_FmtElm_Union,
}

impl StringStream_FmtElm {
    #[inline]
    pub unsafe fn new(value: i32) -> Self {
        let mut this = Self::new_Type(Self::INT);
        *this.data_.u_int_() = value;
        this
    }

    #[inline]
    pub unsafe fn new_i8_ptr(value: *const i8) -> Self {
        let mut this = Self::new_Type(Self::C_STR);
        *this.data_.u_c_str_() = value;
        this
    }

    #[inline]
    pub unsafe fn new_JSFunction(value: Tagged_JSFunction) -> Self {
        let mut this = Self::new_Type(Self::OBJ);
        *this.data_.u_obj_() = value.base.base.ptr();
        this
    }

    #[inline]
    pub unsafe fn new_Map(value: Tagged_Map) -> Self {
        let mut this = Self::new_Type(Self::OBJ);
        *this.data_.u_obj_() = value.base.base.ptr();
        this
    }

    #[inline]
    pub unsafe fn new_Name(value: Tagged_Name) -> Self {
        let mut this = Self::new_Type(Self::OBJ);
        *this.data_.u_obj_() = value.base.base.ptr();
        this
    }

    #[inline]
    pub unsafe fn new_Object(value: Tagged_Object) -> Self {
        let mut this = Self::new_Type(Self::OBJ);
        *this.data_.u_obj_() = value.base.ptr();
        this
    }

    #[inline]
    pub unsafe fn new_JSAny(value: Tagged_JSAny) -> Self {
        let mut this = Self::new_Type(Self::OBJ);
        *this.data_.u_obj_() = value.base.base.ptr();
        this
    }

    #[inline]
    pub unsafe fn new_void_ptr(value: *mut rt::c_void) -> Self {
        let mut this = Self::new_Type(Self::POINTER);
        *this.data_.u_pointer_() = value;
        this
    }
}

pub type StringStream_FmtElm_Type = u32;
impl StringStream_FmtElm {
    pub const INT: StringStream_FmtElm_Type = 0;
    pub const DOUBLE: StringStream_FmtElm_Type = 1;
    pub const C_STR: StringStream_FmtElm_Type = 2;
    pub const LC_STR: StringStream_FmtElm_Type = 3;
    pub const OBJ: StringStream_FmtElm_Type = 4;
    pub const HANDLE: StringStream_FmtElm_Type = 5;
    pub const POINTER: StringStream_FmtElm_Type = 6;

    #[inline]
    pub unsafe fn new_Type(p1: StringStream_FmtElm_Type) -> Self {
        Self { data_: rt::room!(StringStream_FmtElm_Union) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringStream_FmtElm_Union {
    pub u_double_: f64,
}

impl StringStream_FmtElm_Union {
    #[inline(always)]
    pub unsafe fn u_int_(&self) -> *mut i32 { &raw const *self as *mut i32 }

    #[inline(always)]
    pub unsafe fn u_c_str_(&self) -> *mut *const i8 { &raw const *self as *mut *const i8 }

    #[inline(always)]
    pub unsafe fn u_lc_str_(&self) -> *mut *const Vector_const_u16 { &raw const *self as *mut *const Vector_const_u16 }

    #[inline(always)]
    pub unsafe fn u_obj_(&self) -> *mut usize { &raw const *self as *mut usize }

    #[inline(always)]
    pub unsafe fn u_handle_(&self) -> *mut *mut usize { &raw const *self as *mut *mut usize }

    #[inline(always)]
    pub unsafe fn u_pointer_(&self) -> *mut *mut rt::c_void { &raw const *self as *mut *mut rt::c_void }
}

pub type StringStream_ObjectPrintMode = u32;
impl StringStream {
    pub const kPrintObjectConcise: StringStream_ObjectPrintMode = 0;
    pub const kPrintObjectVerbose: StringStream_ObjectPrintMode = 1;

    #[inline]
    pub unsafe fn new(allocator: *mut StringAllocator, object_print_mode: StringStream_ObjectPrintMode) -> Self {
        let mut this = Self {
            allocator_: allocator,
            object_print_mode_: object_print_mode,
            capacity_: Self::kInitialCapacity as u32,
            length_: 0,
            buffer_: std::ptr::null_mut::<i8>(),
        };
        this.buffer_ = ((**(this.allocator_ as *const *const StringAllocator_vtable)).allocate)(
            this.allocator_,
            Self::kInitialCapacity as u32,
        );
        *this.buffer_.add(0) = 0;
        this
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, format: string_view) {
        Self::Add_span_const_FmtElm(this, format, span_const_FmtElm::new());
    }

    #[inline]
    pub unsafe fn Add_const_i8_ptr_f46e(
        this: *mut Self,
        format: string_view,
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
        let elems: [StringStream_FmtElm; 11] = [
            StringStream_FmtElm::new_i8_ptr(args),
            StringStream_FmtElm::new_i8_ptr(args_3),
            StringStream_FmtElm::new(args_4),
            StringStream_FmtElm::new(args_5),
            StringStream_FmtElm::new(args_6),
            StringStream_FmtElm::new(args_7),
            StringStream_FmtElm::new(args_8),
            StringStream_FmtElm::new(args_9 as i32),
            StringStream_FmtElm::new(args_10),
            StringStream_FmtElm::new(args_11),
            StringStream_FmtElm::new_i8_ptr(args_12),
        ];
        Self::Add_span_const_FmtElm(this, format, span_const_FmtElm::new_11(&raw const elems));
    }

    #[inline]
    pub unsafe fn Add_const_i8_ptr_c2d5(
        this: *mut Self,
        format: string_view,
        args: *const i8,
        args_3: *const i8,
        args_4: i32,
        args_5: i32,
    ) {
        let elems: [StringStream_FmtElm; 4] = [
            StringStream_FmtElm::new_i8_ptr(args),
            StringStream_FmtElm::new_i8_ptr(args_3),
            StringStream_FmtElm::new(args_4),
            StringStream_FmtElm::new(args_5),
        ];
        Self::Add_span_const_FmtElm(this, format, span_const_FmtElm::new_4(&raw const elems));
    }

    #[inline]
    pub unsafe fn Add_const_i8_ptr_i32_e4b7(
        this: *mut Self,
        format: string_view,
        args: *const i8,
        args_3: i32,
        args_4: *const i8,
        args_5: i32,
        args_6: i32,
        args_7: i32,
        args_8: i32,
    ) {
        let elems: [StringStream_FmtElm; 7] = [
            StringStream_FmtElm::new_i8_ptr(args),
            StringStream_FmtElm::new(args_3),
            StringStream_FmtElm::new_i8_ptr(args_4),
            StringStream_FmtElm::new(args_5),
            StringStream_FmtElm::new(args_6),
            StringStream_FmtElm::new(args_7),
            StringStream_FmtElm::new(args_8),
        ];
        Self::Add_span_const_FmtElm(this, format, span_const_FmtElm::new_7(&raw const elems));
    }

    #[inline]
    pub unsafe fn Add_const_i8_ptr_Tagged_Map(
        this: *mut Self,
        format: string_view,
        args: *const i8,
        args_3: Tagged_Map,
    ) {
        let elems: [StringStream_FmtElm; 2] =
            [StringStream_FmtElm::new_i8_ptr(args), StringStream_FmtElm::new_Map(args_3)];
        Self::Add_span_const_FmtElm(this, format, span_const_FmtElm::new_2(&raw const elems));
    }

    #[inline]
    pub unsafe fn Add_const_i8_ptr(this: *mut Self, format: string_view, args: *const i8) {
        let elems: [StringStream_FmtElm; 1] = [StringStream_FmtElm::new_i8_ptr(args)];
        Self::Add_span_const_FmtElm(this, format, span_const_FmtElm::new_1(&raw const elems));
    }

    #[inline]
    pub unsafe fn Add_i32_i8_ptr_a4ca(
        this: *mut Self,
        format: string_view,
        args: i32,
        args_3: *mut i8,
        args_4: *mut rt::c_void,
        args_5: i32,
        args_6: i32,
        args_7: i32,
        args_8: *mut rt::c_void,
    ) {
        let elems: [StringStream_FmtElm; 7] = [
            StringStream_FmtElm::new(args),
            StringStream_FmtElm::new_i8_ptr(args_3),
            StringStream_FmtElm::new_void_ptr(args_4),
            StringStream_FmtElm::new(args_5),
            StringStream_FmtElm::new(args_6),
            StringStream_FmtElm::new(args_7),
            StringStream_FmtElm::new_void_ptr(args_8),
        ];
        Self::Add_span_const_FmtElm(this, format, span_const_FmtElm::new_7(&raw const elems));
    }

    #[inline]
    pub unsafe fn Add_i32_i32_i32_i8_a54a(
        this: *mut Self,
        format: string_view,
        args: i32,
        args_3: i32,
        args_4: i32,
        args_5: i8,
        args_6: i32,
        args_7: i32,
        args_8: *const i8,
    ) {
        let elems: [StringStream_FmtElm; 7] = [
            StringStream_FmtElm::new(args),
            StringStream_FmtElm::new(args_3),
            StringStream_FmtElm::new(args_4),
            StringStream_FmtElm::new(args_5 as i32),
            StringStream_FmtElm::new(args_6),
            StringStream_FmtElm::new(args_7),
            StringStream_FmtElm::new_i8_ptr(args_8),
        ];
        Self::Add_span_const_FmtElm(this, format, span_const_FmtElm::new_7(&raw const elems));
    }

    #[inline]
    pub unsafe fn Add_i32_i32_i32_i32_i32_i32_i32(
        this: *mut Self,
        format: string_view,
        args: i32,
        args_3: i32,
        args_4: i32,
        args_5: i32,
        args_6: i32,
        args_7: i32,
        args_8: i32,
    ) {
        let elems: [StringStream_FmtElm; 7] = [
            StringStream_FmtElm::new(args),
            StringStream_FmtElm::new(args_3),
            StringStream_FmtElm::new(args_4),
            StringStream_FmtElm::new(args_5),
            StringStream_FmtElm::new(args_6),
            StringStream_FmtElm::new(args_7),
            StringStream_FmtElm::new(args_8),
        ];
        Self::Add_span_const_FmtElm(this, format, span_const_FmtElm::new_7(&raw const elems));
    }

    #[inline]
    pub unsafe fn Add_i32_Tagged_Object(this: *mut Self, format: string_view, args: i32, args_3: Tagged_Object) {
        let elems: [StringStream_FmtElm; 2] = [StringStream_FmtElm::new(args), StringStream_FmtElm::new_Object(args_3)];
        Self::Add_span_const_FmtElm(this, format, span_const_FmtElm::new_2(&raw const elems));
    }

    #[inline]
    pub unsafe fn Add_i32_void_ptr_i32(
        this: *mut Self,
        format: string_view,
        args: i32,
        args_3: *mut rt::c_void,
        args_4: i32,
    ) {
        let elems: [StringStream_FmtElm; 3] = [
            StringStream_FmtElm::new(args),
            StringStream_FmtElm::new_void_ptr(args_3),
            StringStream_FmtElm::new(args_4),
        ];
        Self::Add_span_const_FmtElm(this, format, span_const_FmtElm::new_3(&raw const elems));
    }

    #[inline]
    pub unsafe fn Add_i32_void_ptr(this: *mut Self, format: string_view, args: i32, args_3: *mut rt::c_void) {
        let elems: [StringStream_FmtElm; 2] =
            [StringStream_FmtElm::new(args), StringStream_FmtElm::new_void_ptr(args_3)];
        Self::Add_span_const_FmtElm(this, format, span_const_FmtElm::new_2(&raw const elems));
    }

    #[inline]
    pub unsafe fn Add_i32(this: *mut Self, format: string_view, args: i32) {
        let elems: [StringStream_FmtElm; 1] = [StringStream_FmtElm::new(args)];
        Self::Add_span_const_FmtElm(this, format, span_const_FmtElm::new_1(&raw const elems));
    }

    #[inline]
    pub unsafe fn Add_u8(this: *mut Self, format: string_view, args: u8) {
        let elems: [StringStream_FmtElm; 1] = [StringStream_FmtElm::new(args as i32)];
        Self::Add_span_const_FmtElm(this, format, span_const_FmtElm::new_1(&raw const elems));
    }

    #[inline]
    pub unsafe fn Add_u32_u8_u8(this: *mut Self, format: string_view, args: u32, args_3: u8, args_4: u8) {
        let elems: [StringStream_FmtElm; 3] = [
            StringStream_FmtElm::new(args as i32),
            StringStream_FmtElm::new(args_3 as i32),
            StringStream_FmtElm::new(args_4 as i32),
        ];
        Self::Add_span_const_FmtElm(this, format, span_const_FmtElm::new_3(&raw const elems));
    }

    #[inline]
    pub unsafe fn Add_u32_Tagged_Object(this: *mut Self, format: string_view, args: u32, args_3: Tagged_Object) {
        let elems: [StringStream_FmtElm; 2] =
            [StringStream_FmtElm::new(args as i32), StringStream_FmtElm::new_Object(args_3)];
        Self::Add_span_const_FmtElm(this, format, span_const_FmtElm::new_2(&raw const elems));
    }

    #[inline]
    pub unsafe fn Add_u32(this: *mut Self, format: string_view, args: u32) {
        let elems: [StringStream_FmtElm; 1] = [StringStream_FmtElm::new(args as i32)];
        Self::Add_span_const_FmtElm(this, format, span_const_FmtElm::new_1(&raw const elems));
    }

    #[inline]
    pub unsafe fn Add_u16(this: *mut Self, format: string_view, args: u16) {
        let elems: [StringStream_FmtElm; 1] = [StringStream_FmtElm::new(args as i32)];
        Self::Add_span_const_FmtElm(this, format, span_const_FmtElm::new_1(&raw const elems));
    }

    #[inline]
    pub unsafe fn Add_Tagged_JSFunction(this: *mut Self, format: string_view, args: Tagged_JSFunction) {
        let elems: [StringStream_FmtElm; 1] = [StringStream_FmtElm::new_JSFunction(args)];
        Self::Add_span_const_FmtElm(this, format, span_const_FmtElm::new_1(&raw const elems));
    }

    #[inline]
    pub unsafe fn Add_Tagged_Object_Tagged_Name(
        this: *mut Self,
        format: string_view,
        args: Tagged_Object,
        args_3: Tagged_Name,
    ) {
        let elems: [StringStream_FmtElm; 2] =
            [StringStream_FmtElm::new_Object(args), StringStream_FmtElm::new_Name(args_3)];
        Self::Add_span_const_FmtElm(this, format, span_const_FmtElm::new_2(&raw const elems));
    }

    #[inline]
    pub unsafe fn Add_Tagged_Object(this: *mut Self, format: string_view, args: Tagged_Object) {
        let elems: [StringStream_FmtElm; 1] = [StringStream_FmtElm::new_Object(args)];
        Self::Add_span_const_FmtElm(this, format, span_const_FmtElm::new_1(&raw const elems));
    }

    #[inline]
    pub unsafe fn Add_Tagged_JSAny(this: *mut Self, format: string_view, args: Tagged_JSAny) {
        let elems: [StringStream_FmtElm; 1] = [StringStream_FmtElm::new_JSAny(args)];
        Self::Add_span_const_FmtElm(this, format, span_const_FmtElm::new_1(&raw const elems));
    }

    #[inline]
    pub unsafe fn Add_void_ptr(this: *mut Self, format: string_view, args: *mut rt::c_void) {
        let elems: [StringStream_FmtElm; 1] = [StringStream_FmtElm::new_void_ptr(args)];
        Self::Add_span_const_FmtElm(this, format, span_const_FmtElm::new_1(&raw const elems));
    }

    #[inline]
    pub unsafe fn OutputToStdOut(this: *mut Self) { Self::OutputToFile(this, *stdout.p()); }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ as i32 }

    pub const kInitialCapacity: i32 = 16;

    #[inline]
    pub unsafe fn full(this: *const Self) -> bool { (*this).capacity_.wrapping_sub((*this).length_) == 1 }
}
