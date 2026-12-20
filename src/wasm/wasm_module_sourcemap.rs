// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-module-sourcemap.cc, src/wasm/wasm-module-sourcemap.h

use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{
    HandleScope, Local_Object, Local_String_, Local_Value, MaybeLocal_ObjectTemplate, MaybeLocal_Value,
};
use crate::include::v8_maybe::Maybe_u32;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{String_, String__WriteFlags, new_string_type};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__vector::vector::{vector_string, vector_usize};
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vlq_base64::VLQBase64Decode;
use crate::src::copies::base::logging::CmpNEImpl_da35;
use crate::src::copies::lib::__algorithm::upper_bound::upper_bound_a9a0;
use crate::src::copies::lib::__iterator::wrap_iter::{op_eq___wrap_iter_const_usize_ptr_ref, op_sub_const_usize_ptr};
use crate::src::copies::lib::__optional::optional::optional_ScriptOrigin;
use crate::src::wasm::std_object_sizes::{ContentSize_string, ContentSize_usize};

impl WasmModuleSourceMap {
    pub unsafe fn ctor(this: *mut Self, v8_isolate: *mut Isolate, src_map_str: Local_String_) {
        (*this).offsets = vector_usize::__Cr_new_ed013();
        (*this).filenames = vector_string::__Cr_new_5aa64();
        (*this).file_idxs = vector_usize::__Cr_new_ed013();
        (*this).source_row = vector_usize::__Cr_new_ed013();
        (*this).valid_ = false;
        if src_map_str.base.base.IsEmpty() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(v8_isolate));
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        let context = Context::New(
            v8_isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        if context.base.base.IsEmpty() {
            return;
        }
        let mut src_map_value = Local_Value::new();
        if !MaybeLocal_Value::ToLocal_Value(
            &JSON::Parse(context, src_map_str, optional_ScriptOrigin::new(nullopt)),
            &raw mut src_map_value,
        ) || !Value::IsObject(Local_Value::op_arrow(&raw const src_map_value))
        {
            return;
        }
        let src_map_obj = Local_Object::Cast_Value(src_map_value);
        let mut version_value = Local_Value::new();
        let mut sources_value = Local_Value::new();
        let mut mappings_value = Local_Value::new();
        let has_valid_version: bool = MaybeLocal_Value::ToLocal_Value(
            &Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&raw const src_map_obj),
                context,
                Local_Value::new_String_(String_::NewFromUtf8Literal_8(
                    v8_isolate,
                    c"version".as_ptr() as *const [i8; 8],
                    new_string_type::kNormal,
                )),
            ),
            &raw mut version_value,
        ) && Value::IsUint32(Local_Value::op_arrow(&raw const version_value));
        let mut version: u32 = 0;
        if !has_valid_version
            || !Maybe_u32::To(
                &Value::Uint32Value(Local_Value::op_arrow(&raw const version_value), context),
                &raw mut version,
            )
            || version != 3
        {
            return;
        }
        let has_valid_sources: bool = MaybeLocal_Value::ToLocal_Value(
            &Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&raw const src_map_obj),
                context,
                Local_Value::new_String_(String_::NewFromUtf8Literal_8(
                    v8_isolate,
                    c"sources".as_ptr() as *const [i8; 8],
                    new_string_type::kNormal,
                )),
            ),
            &raw mut sources_value,
        ) && Value::IsArray(Local_Value::op_arrow(&raw const sources_value));
        if !has_valid_sources {
            return;
        }
        let sources_arr = Local_Object::Cast_Value(sources_value);
        let mut sources_len_value = Local_Value::new();
        if !MaybeLocal_Value::ToLocal_Value(
            &Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&raw const sources_arr),
                context,
                Local_Value::new_String_(String_::NewFromUtf8Literal_7(
                    v8_isolate,
                    c"length".as_ptr() as *const [i8; 7],
                    new_string_type::kNormal,
                )),
            ),
            &raw mut sources_len_value,
        ) {
            return;
        }
        let mut sources_len: u32 = 0;
        if !Maybe_u32::To(
            &Value::Uint32Value(Local_Value::op_arrow(&raw const sources_len_value), context),
            &raw mut sources_len,
        ) {
            return;
        }
        let mut i: u32 = 0;
        while i < sources_len {
            {
                let mut file_name_value = Local_Value::new();
                if !MaybeLocal_Value::ToLocal_Value(
                    &Object::Get(Local_Object::op_arrow(&raw const sources_arr), context, i),
                    &raw mut file_name_value,
                ) || !Value::IsString(Local_Value::op_arrow(&raw const file_name_value))
                {
                    return;
                }
                let file_name = Local_String_::Cast_Value(file_name_value);
                let file_name_sz: usize =
                    String_::Utf8Length(Local_String_::op_arrow(&raw const file_name), v8_isolate).wrapping_add(1);
                let mut file_name_buf = unique_ptr_i8_array::new_i8_ptr_496f(rt::operator_new(rt::array_size::<i8>(
                    file_name_sz,
                    0,
                )) as *mut i8);
                let _file_name_buf = rt::guard(&raw mut file_name_buf);
                String_::WriteUtf8(
                    Local_String_::op_arrow(&raw const file_name),
                    v8_isolate,
                    file_name_buf.get(),
                    file_name_sz,
                    String__WriteFlags::kNullTerminate as i32,
                    std::ptr::null_mut::<usize>(),
                );
                vector_string::emplace_back_i8_ptr(&raw mut (*this).filenames, &mut file_name_buf.get());
            }
            i = i.wrapping_add(1);
        }
        let has_valid_mappings: bool = MaybeLocal_Value::ToLocal_Value(
            &Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&raw const src_map_obj),
                context,
                Local_Value::new_String_(String_::NewFromUtf8Literal_9(
                    v8_isolate,
                    c"mappings".as_ptr() as *const [i8; 9],
                    new_string_type::kNormal,
                )),
            ),
            &raw mut mappings_value,
        ) && Value::IsString(Local_Value::op_arrow(&raw const mappings_value));
        if !has_valid_mappings {
            return;
        }
        let mappings = Local_String_::Cast_Value(mappings_value);
        let mappings_sz: usize =
            String_::Utf8Length(Local_String_::op_arrow(&raw const mappings), v8_isolate).wrapping_add(1);
        let mut mappings_buf =
            unique_ptr_i8_array::new_i8_ptr_496f(rt::operator_new(rt::array_size::<i8>(mappings_sz, 0)) as *mut i8);
        let _mappings_buf = rt::guard(&raw mut mappings_buf);
        String_::WriteUtf8(
            Local_String_::op_arrow(&raw const mappings),
            v8_isolate,
            mappings_buf.get(),
            mappings_sz,
            String__WriteFlags::kNullTerminate as i32,
            std::ptr::null_mut::<usize>(),
        );
        {
            rt::temp!(t_3, string);
            string::ctor_0(t_3.p(), mappings_buf.get(), rt::zeroed!(allocator_i8));
            (*this).valid_ = Self::DecodeMapping(this, t_3.live());
        }
    }

    pub unsafe fn GetSourceLine(this: *const Self, wasm_offset: usize) -> usize {
        let up = upper_bound_a9a0(
            vector_usize::begin_const(&raw const (*this).offsets),
            vector_usize::end_const(&raw const (*this).offsets),
            &raw const wasm_offset,
        );
        let _cmp = CmpNEImpl_da35(vector_usize::begin_const(&raw const (*this).offsets), up);
        rt::check!(_cmp, V8_Fatal, c"offsets.begin() != up");
        let a_2 = vector_usize::begin_const(&raw const (*this).offsets);
        let source_idx = op_sub_const_usize_ptr(up, a_2).wrapping_sub(1) as usize;
        *vector_usize::op_index_const(&raw const (*this).source_row, source_idx)
    }

    pub unsafe fn GetFilename(ret: *mut string, this: *const Self, wasm_offset: usize) {
        let up = upper_bound_a9a0(
            vector_usize::begin_const(&raw const (*this).offsets),
            vector_usize::end_const(&raw const (*this).offsets),
            &raw const wasm_offset,
        );
        let _cmp = CmpNEImpl_da35(vector_usize::begin_const(&raw const (*this).offsets), up);
        rt::check!(_cmp, V8_Fatal, c"offsets.begin() != up");
        let a_2 = vector_usize::begin_const(&raw const (*this).offsets);
        let offset_idx = op_sub_const_usize_ptr(up, a_2).wrapping_sub(1) as usize;
        let filename_idx = *vector_usize::op_index_const(&raw const (*this).file_idxs, offset_idx);
        string::__Cr_ctor_string_ref_366d5(
            ret,
            vector_string::__Cr_op_index_usize_const_b1690(&raw const (*this).filenames, filename_idx),
        );
    }

    pub unsafe fn HasSource(this: *const Self, start: usize, end: usize) -> bool {
        start <= *vector_usize::end_const(&raw const (*this).offsets).op_sub(1).op_deref()
            && end > *vector_usize::begin_const(&raw const (*this).offsets).op_deref()
    }

    pub unsafe fn HasValidEntry(this: *const Self, start: usize, addr: usize) -> bool {
        let up = upper_bound_a9a0(
            vector_usize::begin_const(&raw const (*this).offsets),
            vector_usize::end_const(&raw const (*this).offsets),
            &raw const addr,
        );
        let a_2 = vector_usize::begin_const(&raw const (*this).offsets);
        if op_eq___wrap_iter_const_usize_ptr_ref(up, a_2) {
            return false;
        }
        let a_4 = vector_usize::begin_const(&raw const (*this).offsets);
        let offset_idx = op_sub_const_usize_ptr(up, a_4).wrapping_sub(1) as usize;
        let entry_offset = *vector_usize::op_index_const(&raw const (*this).offsets, offset_idx);
        if entry_offset < start {
            return false;
        }
        true
    }

    pub unsafe fn DecodeMapping(this: *mut Self, s: *const string) -> bool {
        let mut pos: usize = 0;
        let mut gen_col: usize = 0;
        let mut file_idx: usize = 0;
        let mut ori_line: usize = 0;
        let mut qnt: i32 = 0;
        while pos < string::size(s) {
            // Skip redundant commas.
            if *string::op_index_const(s, pos) as u8 == b',' {
                pos = pos.wrapping_add(1);
                continue;
            }
            qnt = VLQBase64Decode(string::c_str(s), string::size(s), &raw mut pos);
            if qnt == i32::MIN {
                return false;
            }
            gen_col = gen_col.wrapping_add(qnt as usize);
            qnt = VLQBase64Decode(string::c_str(s), string::size(s), &raw mut pos);
            if qnt == i32::MIN {
                return false;
            }
            file_idx = file_idx.wrapping_add(qnt as usize);
            qnt = VLQBase64Decode(string::c_str(s), string::size(s), &raw mut pos);
            if qnt == i32::MIN {
                return false;
            }
            ori_line = ori_line.wrapping_add(qnt as usize);
            // Column number in source file is always 0 in source map generated by
            // Emscripten. We just decode this value without further usage of it.
            qnt = VLQBase64Decode(string::c_str(s), string::size(s), &raw mut pos);
            if qnt == i32::MIN {
                return false;
            }
            if pos < string::size(s) && *string::op_index_const(s, pos) as u8 != b',' {
                return false;
            }
            pos = pos.wrapping_add(1);
            vector_usize::__Cr_push_back_usize_ref_dd770(&raw mut (*this).file_idxs, &raw const file_idx);
            vector_usize::__Cr_push_back_usize_ref_dd770(&raw mut (*this).source_row, &raw const ori_line);
            vector_usize::__Cr_push_back_usize_ref_dd770(&raw mut (*this).offsets, &raw const gen_col);
        }
        true
    }

    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        let mut result: usize = size_of::<Self>();
        result = result.wrapping_add(ContentSize_usize(&raw const (*this).offsets));
        result = result.wrapping_add(ContentSize_string(&raw const (*this).filenames));
        for s in rt::each(
            vector_string::__Cr_begin_const_912fb(&raw const (*this).filenames).__i_,
            vector_string::__Cr_end_const_a4519(&raw const (*this).filenames).__i_,
        ) {
            result = result.wrapping_add(string::length(s));
        }
        result = result.wrapping_add(ContentSize_usize(&raw const (*this).file_idxs));
        result = result.wrapping_add(ContentSize_usize(&raw const (*this).source_row));
        result
    }
}

// The class is for decoding and managing source map generated by a WebAssembly
// toolchain (e.g. Emscripten). This implementation mostly complies with the
// specification (https://sourcemaps.info/spec.html), with the following
// accommodations:
// 1. "names" field is an empty array in current source maps of Wasm, hence it
// is not handled;
// 2. The semicolons divides "mappings" field into groups, each of which
// represents a line in the generated code. As *.wasm is in binary format, there
// is one "line" of generated code, and ";" is treated as illegal symbol in
// "mappings".
// 3. Though each comma-separated section may contains 1, 4 or 5 fields, we only
// consider "mappings" with 4 fields, i.e. start line of generated code, index
// into "sources" fields, start line of source code and start column of source
// code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMap {
    pub offsets: vector_usize,
    pub filenames: vector_string,
    pub file_idxs: vector_usize,
    pub source_row: vector_usize,
    pub valid_: bool,
}

impl WasmModuleSourceMap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_usize::__Cr_dtor_37e37(&raw mut (*this).source_row);
        vector_usize::__Cr_dtor_37e37(&raw mut (*this).file_idxs);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).filenames);
        vector_usize::__Cr_dtor_37e37(&raw mut (*this).offsets);
    }

    // Member valid_ is true only if the source map complies with specification
    // and can be correctly decoded.
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool { (*this).valid_ }
}
