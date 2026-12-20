// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-module-sourcemap.cc, src/wasm/wasm-module-sourcemap.h

use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{String_, String__WriteFlags, new_string_type};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::__algorithm::upper_bound::upper_bound_a9a0;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_sub_T_T_218_d2053};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_ScriptOrigin_1};
use crate::lib::__vector::vector::{vector_ElementOfImplCorpusType, vector_string};
use crate::lib::string::basic_string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vlq_base64::VLQBase64Decode;
use crate::src::copies::base::logging::CmpNEImpl_da35;
use crate::src::wasm::std_object_sizes::ContentSize;

impl WasmModuleSourceMap {
    pub unsafe fn ctor(this: *mut Self, v8_isolate: *mut Isolate, src_map_str: Local<String_>) {
        (*this).offsets = vector_ElementOfImplCorpusType::new();
        (*this).filenames = vector_string::new();
        (*this).file_idxs = vector_ElementOfImplCorpusType::new();
        (*this).source_row = vector_ElementOfImplCorpusType::new();
        (*this).valid_ = false;
        if src_map_str.base.base.IsEmpty() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(v8_isolate));
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, v8_isolate);
        let _try_catch = rt::guard(try_catch);
        let context = Context::New(
            v8_isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        if context.base.base.IsEmpty() {
            return;
        }
        let mut src_map_value = Local::<Value>::new();
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &JSON::Parse(
                context,
                src_map_str,
                __Cr_optional_695cf::<ScriptOrigin, __optional_move_base_ScriptOrigin_1>::__Cr_new_nullopt_t_5c5bd(
                    nullopt,
                ),
            ),
            &raw mut src_map_value,
        ) || !Value::IsObject(Local::<Value>::op_arrow(&raw const src_map_value))
        {
            return;
        }
        let src_map_obj = Local::<Object>::v8_Cast_T_416_d5435::<Value>(src_map_value);
        let mut version_value = Local::<Value>::new();
        let mut sources_value = Local::<Value>::new();
        let mut mappings_value = Local::<Value>::new();
        let has_valid_version = MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const src_map_obj),
                context,
                Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<8, 8>(
                    v8_isolate,
                    c"version".as_ptr() as *const [i8; 8],
                    new_string_type::kNormal,
                )),
            ),
            &raw mut version_value,
        ) && Value::IsUint32(Local::<Value>::op_arrow(&raw const version_value));
        let mut version: u32 = 0;
        if !has_valid_version
            || !Maybe::<u32>::v8_To_T_const_78c1d(
                &Value::Uint32Value(Local::<Value>::op_arrow(&raw const version_value), context),
                &raw mut version,
            )
            || version != 3
        {
            return;
        }
        let has_valid_sources = MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const src_map_obj),
                context,
                Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<8, 8>(
                    v8_isolate,
                    c"sources".as_ptr() as *const [i8; 8],
                    new_string_type::kNormal,
                )),
            ),
            &raw mut sources_value,
        ) && Value::IsArray(Local::<Value>::op_arrow(&raw const sources_value));
        if !has_valid_sources {
            return;
        }
        let sources_arr = Local::<Object>::v8_Cast_T_416_d5435::<Value>(sources_value);
        let mut sources_len_value = Local::<Value>::new();
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const sources_arr),
                context,
                Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<7, 7>(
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
        if !Maybe::<u32>::v8_To_T_const_78c1d(
            &Value::Uint32Value(Local::<Value>::op_arrow(&raw const sources_len_value), context),
            &raw mut sources_len,
        ) {
            return;
        }
        let mut i: u32 = 0;
        while i < sources_len {
            {
                let mut file_name_value = Local::<Value>::new();
                if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                    &Object::Get(Local::<Object>::op_arrow(&raw const sources_arr), context, i),
                    &raw mut file_name_value,
                ) || !Value::IsString(Local::<Value>::op_arrow(&raw const file_name_value))
                {
                    return;
                }
                let file_name = Local::<String_>::v8_Cast_T_416_d5435::<Value>(file_name_value);
                let file_name_sz =
                    String_::Utf8Length(Local::<String_>::op_arrow(&raw const file_name), v8_isolate).wrapping_add(1);
                let mut file_name_buf =
                    unique_ptr_i8_array::new_445(rt::operator_new(rt::array_size::<i8>(file_name_sz, 0)) as *mut i8);
                let _file_name_buf = rt::guard(&raw mut file_name_buf);
                String_::WriteUtf8(
                    Local::<String_>::op_arrow(&raw const file_name),
                    v8_isolate,
                    file_name_buf.get(),
                    file_name_sz,
                    String__WriteFlags::kNullTerminate as i32,
                    std::ptr::null_mut::<usize>(),
                );
                vector_string::emplace_back_i8_ptr_ref_1091(&raw mut (*this).filenames, &mut file_name_buf.get());
            }
            i = i.wrapping_add(1);
        }
        let has_valid_mappings = MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const src_map_obj),
                context,
                Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<9, 9>(
                    v8_isolate,
                    c"mappings".as_ptr() as *const [i8; 9],
                    new_string_type::kNormal,
                )),
            ),
            &raw mut mappings_value,
        ) && Value::IsString(Local::<Value>::op_arrow(&raw const mappings_value));
        if !has_valid_mappings {
            return;
        }
        let mappings = Local::<String_>::v8_Cast_T_416_d5435::<Value>(mappings_value);
        let mappings_sz =
            String_::Utf8Length(Local::<String_>::op_arrow(&raw const mappings), v8_isolate).wrapping_add(1);
        let mut mappings_buf =
            unique_ptr_i8_array::new_445(rt::operator_new(rt::array_size::<i8>(mappings_sz, 0)) as *mut i8);
        let _mappings_buf = rt::guard(&raw mut mappings_buf);
        String_::WriteUtf8(
            Local::<String_>::op_arrow(&raw const mappings),
            v8_isolate,
            mappings_buf.get(),
            mappings_sz,
            String__WriteFlags::kNullTerminate as i32,
            std::ptr::null_mut::<usize>(),
        );
        {
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_3.p(), mappings_buf.get(), rt::zeroed!(allocator<i8>));
            (*this).valid_ = Self::DecodeMapping(this, t_3.live());
        }
    }

    /// This function is responsible for looking up an offset's corresponding line
    /// number in source file. It should only be called when current function is
    /// checked with IsValid, HasSource and HasValidEntry.
    pub unsafe fn GetSourceLine(this: *const Self, wasm_offset: usize) -> usize {
        let up = upper_bound_a9a0(
            vector_ElementOfImplCorpusType::begin_const(&raw const (*this).offsets),
            vector_ElementOfImplCorpusType::end_const(&raw const (*this).offsets),
            &raw const wasm_offset,
        );
        let _cmp = CmpNEImpl_da35(vector_ElementOfImplCorpusType::begin_const(&raw const (*this).offsets), up);
        rt::check!(_cmp, V8_Fatal, c"offsets.begin() != up");
        let source_idx = __Cr_op_sub_T_T_218_d2053::<usize>(
            up,
            vector_ElementOfImplCorpusType::begin_const(&raw const (*this).offsets),
        )
        .wrapping_sub(1) as usize;
        *vector_ElementOfImplCorpusType::op_index_const(&raw const (*this).source_row, source_idx)
    }

    /// This function is responsible for looking up an offset's corresponding
    /// source file name. It should only be called when current function is checked
    /// with IsValid, HasSource and HasValidEntry.
    pub unsafe fn GetFilename(ret: *mut basic_string<i8>, this: *const Self, wasm_offset: usize) {
        let up = upper_bound_a9a0(
            vector_ElementOfImplCorpusType::begin_const(&raw const (*this).offsets),
            vector_ElementOfImplCorpusType::end_const(&raw const (*this).offsets),
            &raw const wasm_offset,
        );
        let _cmp = CmpNEImpl_da35(vector_ElementOfImplCorpusType::begin_const(&raw const (*this).offsets), up);
        rt::check!(_cmp, V8_Fatal, c"offsets.begin() != up");
        let offset_idx = __Cr_op_sub_T_T_218_d2053::<usize>(
            up,
            vector_ElementOfImplCorpusType::begin_const(&raw const (*this).offsets),
        )
        .wrapping_sub(1) as usize;
        let filename_idx = *vector_ElementOfImplCorpusType::op_index_const(&raw const (*this).file_idxs, offset_idx);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            ret,
            vector_string::op_index_const(&raw const (*this).filenames, filename_idx),
        );
    }

    /// Given a function located at [start, end) in Wasm Module, this function
    /// checks if this function has its corresponding source code.
    pub unsafe fn HasSource(this: *const Self, start: usize, end: usize) -> bool {
        start
            <= *vector_ElementOfImplCorpusType::end_const(&raw const (*this).offsets)
                .__Cr_op_sub_isize_const_2c247(1)
                .op_deref()
            && end > *vector_ElementOfImplCorpusType::begin_const(&raw const (*this).offsets).op_deref()
    }

    /// Given a function's base address start and an address addr within, this
    /// function checks if the address can be mapped to an offset in this function.
    /// For example, we have the following memory layout for Wasm functions, foo
    /// and bar, and O1, O2, O3 and O4 are the decoded offsets of source map:
    ///
    /// O1 --- O2 ----- O3 ----- O4
    /// --->|<-foo->|<--bar->|<-----
    /// --------------A-------------
    ///
    /// Address A of function bar should be mapped to its nearest lower offset, O2.
    /// However, O2 is an address of function foo, thus, this mapping is treated as
    /// invalid.
    pub unsafe fn HasValidEntry(this: *const Self, start: usize, addr: usize) -> bool {
        let up = upper_bound_a9a0(
            vector_ElementOfImplCorpusType::begin_const(&raw const (*this).offsets),
            vector_ElementOfImplCorpusType::end_const(&raw const (*this).offsets),
            &raw const addr,
        );
        if __Cr_op_eq_T_T_1f82b::<usize>(up, vector_ElementOfImplCorpusType::begin_const(&raw const (*this).offsets)) {
            return false;
        }
        let offset_idx = __Cr_op_sub_T_T_218_d2053::<usize>(
            up,
            vector_ElementOfImplCorpusType::begin_const(&raw const (*this).offsets),
        )
        .wrapping_sub(1) as usize;
        let entry_offset = *vector_ElementOfImplCorpusType::op_index_const(&raw const (*this).offsets, offset_idx);
        if entry_offset < start {
            return false;
        }
        true
    }

    pub unsafe fn DecodeMapping(this: *mut Self, s: *const basic_string<i8>) -> bool {
        let mut pos: usize = 0;
        let mut gen_col: usize = 0;
        let mut file_idx: usize = 0;
        let mut ori_line: usize = 0;
        let mut qnt: i32 = 0;
        while pos < <basic_string<i8>>::__Cr_size_const_a6eef(s) {
            // Skip redundant commas.
            if *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(s, pos) as u8 == b',' {
                pos = pos.wrapping_add(1);
                continue;
            }
            qnt = VLQBase64Decode(
                <basic_string<i8>>::__Cr_c_str_const_e0295(s),
                <basic_string<i8>>::__Cr_size_const_a6eef(s),
                &raw mut pos,
            );
            if qnt == i32::MIN {
                return false;
            }
            gen_col = gen_col.wrapping_add(qnt as usize);
            qnt = VLQBase64Decode(
                <basic_string<i8>>::__Cr_c_str_const_e0295(s),
                <basic_string<i8>>::__Cr_size_const_a6eef(s),
                &raw mut pos,
            );
            if qnt == i32::MIN {
                return false;
            }
            file_idx = file_idx.wrapping_add(qnt as usize);
            qnt = VLQBase64Decode(
                <basic_string<i8>>::__Cr_c_str_const_e0295(s),
                <basic_string<i8>>::__Cr_size_const_a6eef(s),
                &raw mut pos,
            );
            if qnt == i32::MIN {
                return false;
            }
            ori_line = ori_line.wrapping_add(qnt as usize);
            // Column number in source file is always 0 in source map generated by
            // Emscripten. We just decode this value without further usage of it.
            qnt = VLQBase64Decode(
                <basic_string<i8>>::__Cr_c_str_const_e0295(s),
                <basic_string<i8>>::__Cr_size_const_a6eef(s),
                &raw mut pos,
            );
            if qnt == i32::MIN {
                return false;
            }
            if pos < <basic_string<i8>>::__Cr_size_const_a6eef(s)
                && *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(s, pos) as u8 != b','
            {
                return false;
            }
            pos = pos.wrapping_add(1);
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(&raw mut (*this).file_idxs, file_idx);
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(&raw mut (*this).source_row, ori_line);
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(&raw mut (*this).offsets, gen_col);
        }
        true
    }

    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        let mut result: usize = size_of::<Self>();
        result = result.wrapping_add(ContentSize::<usize>(&raw const (*this).offsets));
        result = result.wrapping_add(ContentSize::<basic_string<i8>>(&raw const (*this).filenames));
        for s in rt::each(
            vector_string::begin_const(&raw const (*this).filenames).__i_,
            vector_string::end_const(&raw const (*this).filenames).__i_,
        ) {
            result = result.wrapping_add(<basic_string<i8>>::__Cr_length_const_f9999(s));
        }
        result = result.wrapping_add(ContentSize::<usize>(&raw const (*this).file_idxs));
        result = result.wrapping_add(ContentSize::<usize>(&raw const (*this).source_row));
        result
    }
}

/// The class is for decoding and managing source map generated by a WebAssembly
/// toolchain (e.g. Emscripten). This implementation mostly complies with the
/// specification (https://sourcemaps.info/spec.html), with the following
/// accommodations:
/// 1. "names" field is an empty array in current source maps of Wasm, hence it
/// is not handled;
/// 2. The semicolons divides "mappings" field into groups, each of which
/// represents a line in the generated code. As *.wasm is in binary format, there
/// is one "line" of generated code, and ";" is treated as illegal symbol in
/// "mappings".
/// 3. Though each comma-separated section may contains 1, 4 or 5 fields, we only
/// consider "mappings" with 4 fields, i.e. start line of generated code, index
/// into "sources" fields, start line of source code and start column of source
/// code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMap {
    pub offsets: vector_ElementOfImplCorpusType,
    pub filenames: vector_string,
    pub file_idxs: vector_ElementOfImplCorpusType,
    pub source_row: vector_ElementOfImplCorpusType,
    // As column number in source file is always 0 in source map generated by
    // WebAssembly toolchain, we will not store this value.
    pub valid_: bool,
}

impl WasmModuleSourceMap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ElementOfImplCorpusType::__Cr_dtor_6810b(&raw mut (*this).source_row);
        vector_ElementOfImplCorpusType::__Cr_dtor_6810b(&raw mut (*this).file_idxs);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).filenames);
        vector_ElementOfImplCorpusType::__Cr_dtor_6810b(&raw mut (*this).offsets);
    }

    /// Member valid_ is true only if the source map complies with specification
    /// and can be correctly decoded.
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool { (*this).valid_ }
}
