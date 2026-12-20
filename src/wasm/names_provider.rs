// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/names-provider.cc, src/wasm/names-provider.h

use crate::lib::__atomic::atomic::{__atomic_base_bool_0, atomic_bool};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::unique_array::UniqueArray_i8;
use crate::src::base::vector::Vector_const_u8;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_DecodedNameSection;
use crate::src::copies::lib::__utility::pair::{pair_const_u32_string, pair_const_u32_vector_UniqueArray_i8};
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_u16_afb8d, vector_UniqueArray_i8, vector_WasmExport, vector_WasmImport,
};
use crate::src::copies::lib::map::{
    __map_const_iterator_3efa, __map_const_iterator_9dff, __map_iterator_0cae, __map_iterator_ddf6, map_u32_string,
    map_u32_vector_UniqueArray_i8, op_ne___map_const_iterator_3efa_ref, op_ne___map_const_iterator_9dff_ref,
    op_ne___map_iterator_0cae_ref, op_ne___map_iterator_ddf6_ref,
};
use crate::src::flags::flags::v8_flags;
use crate::src::strings::unicode_decoder::{Utf8Decoder, Utf8DecoderBase_Utf8Decoder};
use crate::src::utils::utils::PrintF;
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::module_decoder::{DecodeCanonicalTypeNames, DecodedNameSection};
use crate::src::wasm::std_object_sizes::{ContentSize_u32_string, ContentSize_u32_vector_UniqueArray_i8};
use crate::src::wasm::string_builder::{StringBuilder, op_shl, op_shl_i8_ptr, op_shl_string_ref, op_shl_u32};
use crate::src::wasm::value_type::{
    CanonicalTypeIndex, CanonicalValueType, HeapType, ModuleTypeIndex, ValueType, ValueTypeBase,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::{
    kExternalExactFunction, kExternalFunction, kExternalGlobal, kExternalMemory, kExternalTable, kExternalTag,
};
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_module::{
    IndirectNameMap, LazilyGeneratedNames, ModuleWireBytes, NameMap, WasmExport, WasmImport, WasmModule, WireBytesRef,
};

impl NamesProvider {
    pub unsafe fn ctor(this: *mut Self, module: *const WasmModule, wire_bytes: Vector_const_u8) {
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).has_decoded_ = false;
        (*this).has_computed_function_import_names_ = false;
        (*this).has_computed_import_names_ = false;
        (*this).module_ = module;
        (*this).wire_bytes_ = wire_bytes;
        (*this).name_section_names_ = unique_ptr_DecodedNameSection::new_3a04();
        map_u32_string::ctor(&raw mut (*this).import_export_function_names_);
        map_u32_string::ctor(&raw mut (*this).import_export_table_names_);
        map_u32_string::ctor(&raw mut (*this).import_export_memory_names_);
        map_u32_string::ctor(&raw mut (*this).import_export_global_names_);
        map_u32_string::ctor(&raw mut (*this).import_export_tag_names_);
    }

    pub unsafe fn dtor(this: *mut Self) {
        map_u32_string::dtor(&raw mut (*this).import_export_tag_names_);
        map_u32_string::dtor(&raw mut (*this).import_export_global_names_);
        map_u32_string::dtor(&raw mut (*this).import_export_memory_names_);
        map_u32_string::dtor(&raw mut (*this).import_export_table_names_);
        map_u32_string::dtor(&raw mut (*this).import_export_function_names_);
        unique_ptr_DecodedNameSection::dtor(&raw mut (*this).name_section_names_);
        Mutex::dtor(&raw mut (*this).mutex_);
    }

    pub unsafe fn DecodeNamesIfNotYetDone(this: *mut Self) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        if (*this).has_decoded_ {
            return;
        }
        (*this).has_decoded_ = true;
        let p_1 = rt::operator_new(size_of::<DecodedNameSection>()) as *mut DecodedNameSection;
        DecodedNameSection::ctor(p_1, (*this).wire_bytes_, (*(*this).module_).name_section);
        unique_ptr_DecodedNameSection::reset(&raw mut (*this).name_section_names_, p_1);
        Self::ComputeNamesFromImportsExports(this);
    }

    // Function names are generally handled separately from other names; in
    // particular we support decoding function names without decoding any other
    // names, in which case also computing fallback names from imports and exports
    // must happen separately.
    pub unsafe fn ComputeFunctionNamesFromImportsExports(this: *mut Self) {
        (*this).has_computed_function_import_names_ = true;
        // When tracing streaming compilations, we might not yet have wire bytes.
        if (*this).wire_bytes_.empty() {
            return;
        }
        let range_1: *const vector_WasmImport = &raw const (*(*this).module_).import_table;
        for import in rt::each(vector_WasmImport::begin(range_1).__i_, vector_WasmImport::end_const(range_1).__i_) {
            if (*import).kind != kExternalFunction && (*import).kind != kExternalExactFunction {
                continue;
            }
            if LazilyGeneratedNames::Has(
                &raw mut (*((*this).module_ as *mut WasmModule)).lazily_generated_names,
                (*import).index,
            ) {
                continue;
            }
            Self::ComputeImportName(this, import, &raw mut (*this).import_export_function_names_);
        }
        let range_2: *const vector_WasmExport = &raw const (*(*this).module_).export_table;
        for ex in rt::each(vector_WasmExport::begin_const(range_2).__i_, vector_WasmExport::end_const(range_2).__i_) {
            if (*ex).kind != kExternalFunction {
                continue;
            }
            if LazilyGeneratedNames::Has(
                &raw mut (*((*this).module_ as *mut WasmModule)).lazily_generated_names,
                (*ex).index,
            ) {
                continue;
            }
            Self::ComputeExportName(this, ex, &raw mut (*this).import_export_function_names_);
        }
    }

    pub unsafe fn ComputeNamesFromImportsExports(this: *mut Self) {
        (*this).has_computed_import_names_ = true;
        // When tracing streaming compilations, we might not yet have wire bytes.
        if (*this).wire_bytes_.empty() {
            return;
        }
        let range_1: *const vector_WasmImport = &raw const (*(*this).module_).import_table;
        for import in rt::values(vector_WasmImport::begin(range_1).__i_, vector_WasmImport::end_const(range_1).__i_) {
            match import.kind {
                kExternalFunction | kExternalExactFunction => {}
                kExternalTable => {
                    if NameMap::Has(&raw const (*(*this).name_section_names_.op_arrow()).table_names_, import.index) {
                        continue;
                    }
                    Self::ComputeImportName(this, &raw const import, &raw mut (*this).import_export_table_names_);
                }
                kExternalMemory => {
                    if NameMap::Has(&raw const (*(*this).name_section_names_.op_arrow()).memory_names_, import.index) {
                        continue;
                    }
                    Self::ComputeImportName(this, &raw const import, &raw mut (*this).import_export_memory_names_);
                }
                kExternalGlobal => {
                    if NameMap::Has(&raw const (*(*this).name_section_names_.op_arrow()).global_names_, import.index) {
                        continue;
                    }
                    Self::ComputeImportName(this, &raw const import, &raw mut (*this).import_export_global_names_);
                }
                kExternalTag => {
                    if NameMap::Has(&raw const (*(*this).name_section_names_.op_arrow()).tag_names_, import.index) {
                        continue;
                    }
                    Self::ComputeImportName(this, &raw const import, &raw mut (*this).import_export_tag_names_);
                }
                _ => {}
            }
        }
        let range_2: *const vector_WasmExport = &raw const (*(*this).module_).export_table;
        for ex in rt::each(vector_WasmExport::begin_const(range_2).__i_, vector_WasmExport::end_const(range_2).__i_) {
            match (*ex).kind {
                kExternalFunction | kExternalExactFunction => {}
                kExternalTable => {
                    if NameMap::Has(&raw const (*(*this).name_section_names_.op_arrow()).table_names_, (*ex).index) {
                        continue;
                    }
                    Self::ComputeExportName(this, ex, &raw mut (*this).import_export_table_names_);
                }
                kExternalMemory => {
                    if NameMap::Has(&raw const (*(*this).name_section_names_.op_arrow()).memory_names_, (*ex).index) {
                        continue;
                    }
                    Self::ComputeExportName(this, ex, &raw mut (*this).import_export_memory_names_);
                }
                kExternalGlobal => {
                    if NameMap::Has(&raw const (*(*this).name_section_names_.op_arrow()).global_names_, (*ex).index) {
                        continue;
                    }
                    Self::ComputeExportName(this, ex, &raw mut (*this).import_export_global_names_);
                }
                kExternalTag => {
                    if NameMap::Has(&raw const (*(*this).name_section_names_.op_arrow()).tag_names_, (*ex).index) {
                        continue;
                    }
                    Self::ComputeExportName(this, ex, &raw mut (*this).import_export_tag_names_);
                }
                _ => {}
            }
        }
    }
}

// Any disallowed characters get replaced with '_'. Reference:
// https://webassembly.github.io/spec/core/text/values.html#text-id
pub static kIdentifierChar: rt::Const<[i8; 96]> = rt::Const::new(rt::chars(
    b"_!_#$%&'__*+_-./0123456789:_<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ_\\_^_`abcdefghijklmnopqrstuvwxyz_|_~_",
));

// To match legacy wasmparser behavior, we emit one '_' per invalid UTF16
// code unit.
// We could decide that we don't care much how exactly non-ASCII names are
// rendered and simplify this to "one '_' per invalid UTF8 byte".
pub unsafe fn SanitizeUnicodeName(out: *mut StringBuilder, utf8_src: *const u8, length: usize) {
    if length == 0 {
        return;
    }
    let utf8_data = Vector_const_u8::new_u8_ptr(utf8_src, length);
    let mut decoder = rt::room!(Utf8Decoder);
    Utf8Decoder::ctor(&raw mut decoder, utf8_data);
    let mut utf16 = rt::room!(__Cr_vector_u16_afb8d);
    __Cr_vector_u16_afb8d::ctor(&raw mut utf16, decoder.base.utf16_length() as usize);
    let _utf16 = rt::guard(&raw mut utf16);
    Utf8DecoderBase_Utf8Decoder::Decode_u16(
        &raw mut decoder.base,
        __Cr_vector_u16_afb8d::data(&raw mut utf16),
        utf8_data,
    );
    for c in
        rt::values(__Cr_vector_u16_afb8d::begin(&raw mut utf16).__i_, __Cr_vector_u16_afb8d::end(&raw mut utf16).__i_)
    {
        if c < 32 || c >= 127 {
            op_shl(out, b'_' as i8);
        } else {
            op_shl(out, *(kIdentifierChar.p() as *const i8).offset((c as i32).wrapping_sub(32) as isize));
        }
    }
}

impl NamesProvider {
    pub unsafe fn ComputeImportName(this: *mut Self, import: *const WasmImport, target: *mut map_u32_string) {
        let mod_start: *const u8 = (*this).wire_bytes_.begin().offset((*import).module_name.offset() as isize);
        let mod_length = (*import).module_name.length() as usize;
        let field_start: *const u8 = (*this).wire_bytes_.begin().offset((*import).field_name.offset() as isize);
        let field_length = (*import).field_name.length() as usize;
        rt::large!(buffer, StringBuilder);
        StringBuilder::ctor(buffer);
        let _buffer = rt::guard(buffer);
        op_shl(buffer, b'$' as i8);
        SanitizeUnicodeName(buffer, mod_start, mod_length);
        op_shl(buffer, b'.' as i8);
        SanitizeUnicodeName(buffer, field_start, field_length);
        {
            rt::temp!(t_1, string);
            string::ctor_i8_ptr(
                t_1.p(),
                StringBuilder::start(buffer),
                StringBuilder::length(buffer),
                rt::zeroed!(allocator_i8),
            );
            let a_2 = t_1.live();
            string::__Cr_op_assign_string_ref_7549b(map_u32_string::op_index(target, &raw const (*import).index), a_2)
        };
    }

    pub unsafe fn ComputeExportName(this: *mut Self, ex: *const WasmExport, target: *mut map_u32_string) {
        if op_ne___map_iterator_ddf6_ref(
            map_u32_string::find(target, &raw const (*ex).index),
            map_u32_string::end(target),
        ) {
            return;
        }
        let length = (*ex).name.length() as usize;
        if length == 0 {
            return;
        }
        rt::large!(buffer, StringBuilder);
        StringBuilder::ctor(buffer);
        let _buffer = rt::guard(buffer);
        op_shl(buffer, b'$' as i8);
        SanitizeUnicodeName(buffer, (*this).wire_bytes_.begin().offset((*ex).name.offset() as isize), length);
        {
            rt::temp!(t_1, string);
            string::ctor_i8_ptr(
                t_1.p(),
                StringBuilder::start(buffer),
                StringBuilder::length(buffer),
                rt::zeroed!(allocator_i8),
            );
            let a_2 = t_1.live();
            string::__Cr_op_assign_string_ref_7549b(map_u32_string::op_index(target, &raw const (*ex).index), a_2)
        };
    }
}

#[inline(always)]
pub unsafe fn MaybeAddComment(out: *mut StringBuilder, index: u32, add_comment: bool) {
    if add_comment {
        op_shl_i8_ptr(op_shl_u32(op_shl_i8_ptr(out, c" (;".as_ptr()), index), c";)".as_ptr());
    }
}

impl NamesProvider {
    pub unsafe fn WriteRef(this: *mut Self, out: *mut StringBuilder, ref_: WireBytesRef) {
        StringBuilder::write_u8_ptr(
            out,
            (*this).wire_bytes_.begin().offset(ref_.offset() as isize),
            ref_.length() as usize,
        );
    }

    pub unsafe fn PrintFunctionName(
        this: *mut Self,
        out: *mut StringBuilder,
        function_index: u32,
        behavior: NamesProvider_FunctionNamesBehavior,
        index_as_comment: NamesProvider_IndexAsComment,
    ) {
        // Function names are stored elsewhere, because we need to access them
        // during (streaming) compilation when the NamesProvider isn't ready yet.
        let ref_ = LazilyGeneratedNames::LookupFunctionName(
            &raw mut (*((*this).module_ as *mut WasmModule)).lazily_generated_names,
            ModuleWireBytes::new((*this).wire_bytes_),
            function_index,
        );
        if ref_.is_set() {
            if behavior == Self::kDevTools {
                op_shl(out, b'$' as i8);
                Self::WriteRef(this, out, ref_);
                MaybeAddComment(out, function_index, index_as_comment);
            } else {
                // For kWasmInternal behavior, function names don't get a `$` prefix.
                Self::WriteRef(this, out, ref_);
            }
            return;
        }
        if behavior == Self::kWasmInternal {
            return;
        }
        {
            let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
            if !(*this).has_computed_function_import_names_ {
                Self::ComputeFunctionNamesFromImportsExports(this);
            }
        }
        let it = map_u32_string::find(&raw mut (*this).import_export_function_names_, &raw const function_index);
        if op_ne___map_iterator_ddf6_ref(it, map_u32_string::end(&raw mut (*this).import_export_function_names_)) {
            op_shl_string_ref(out, &raw const (*__map_iterator_ddf6::op_arrow(&raw const it)).second);
            MaybeAddComment(out, function_index, index_as_comment);
        } else {
            op_shl_u32(op_shl_i8_ptr(out, c"$func".as_ptr()), function_index);
        }
    }
}

pub unsafe fn Get(map: *const NameMap, index: u32) -> WireBytesRef {
    let result = NameMap::Get(map, index);
    if result.is_null() {
        return WireBytesRef::new();
    }
    *result
}

pub unsafe fn Get_IndirectNameMap_ref(map: *const IndirectNameMap, outer_index: u32, inner_index: u32) -> WireBytesRef {
    let inner = IndirectNameMap::Get(map, outer_index);
    if inner.is_null() {
        return WireBytesRef::new();
    }
    Get(inner, inner_index)
}

impl NamesProvider {
    pub unsafe fn PrintLocalName(
        this: *mut Self,
        out: *mut StringBuilder,
        function_index: u32,
        local_index: u32,
        index_as_comment: NamesProvider_IndexAsComment,
    ) {
        Self::DecodeNamesIfNotYetDone(this);
        let ref_ = Get_IndirectNameMap_ref(
            &raw const (*(*this).name_section_names_.op_arrow()).local_names_,
            function_index,
            local_index,
        );
        if ref_.is_set() {
            op_shl(out, b'$' as i8);
            Self::WriteRef(this, out, ref_);
            MaybeAddComment(out, local_index, index_as_comment);
        } else {
            op_shl_u32(op_shl_i8_ptr(out, c"$var".as_ptr()), local_index);
        }
    }

    pub unsafe fn PrintLabelName(
        this: *mut Self,
        out: *mut StringBuilder,
        function_index: u32,
        label_index: u32,
        fallback_index: u32,
    ) {
        Self::DecodeNamesIfNotYetDone(this);
        let ref_ = Get_IndirectNameMap_ref(
            &raw const (*(*this).name_section_names_.op_arrow()).label_names_,
            function_index,
            label_index,
        );
        if ref_.is_set() {
            op_shl(out, b'$' as i8);
            Self::WriteRef(this, out, ref_);
        } else {
            op_shl_u32(op_shl_i8_ptr(out, c"$label".as_ptr()), fallback_index);
        }
    }

    pub unsafe fn PrintTypeName(
        this: *mut Self,
        out: *mut StringBuilder,
        type_index: u32,
        index_as_comment: NamesProvider_IndexAsComment,
    ) {
        Self::DecodeNamesIfNotYetDone(this);
        let ref_ = Get(&raw const (*(*this).name_section_names_.op_arrow()).type_names_, type_index);
        if ref_.is_set() {
            op_shl(out, b'$' as i8);
            Self::WriteRef(this, out, ref_);
            MaybeAddComment(out, type_index, index_as_comment);
            return;
        }
        op_shl_u32(op_shl_i8_ptr(out, c"$type".as_ptr()), type_index);
    }

    pub unsafe fn PrintTableName(
        this: *mut Self,
        out: *mut StringBuilder,
        table_index: u32,
        index_as_comment: NamesProvider_IndexAsComment,
    ) {
        Self::DecodeNamesIfNotYetDone(this);
        let ref_ = Get(&raw const (*(*this).name_section_names_.op_arrow()).table_names_, table_index);
        if ref_.is_set() {
            op_shl(out, b'$' as i8);
            Self::WriteRef(this, out, ref_);
            MaybeAddComment(out, table_index, index_as_comment);
            return;
        }
        let it = map_u32_string::find(&raw mut (*this).import_export_table_names_, &raw const table_index);
        if op_ne___map_iterator_ddf6_ref(it, map_u32_string::end(&raw mut (*this).import_export_table_names_)) {
            op_shl_string_ref(out, &raw const (*__map_iterator_ddf6::op_arrow(&raw const it)).second);
            MaybeAddComment(out, table_index, index_as_comment);
            return;
        }
        op_shl_u32(op_shl_i8_ptr(out, c"$table".as_ptr()), table_index);
    }

    pub unsafe fn PrintMemoryName(
        this: *mut Self,
        out: *mut StringBuilder,
        memory_index: u32,
        index_as_comment: NamesProvider_IndexAsComment,
    ) {
        Self::DecodeNamesIfNotYetDone(this);
        let ref_ = Get(&raw const (*(*this).name_section_names_.op_arrow()).memory_names_, memory_index);
        if ref_.is_set() {
            op_shl(out, b'$' as i8);
            Self::WriteRef(this, out, ref_);
            MaybeAddComment(out, memory_index, index_as_comment);
            return;
        }
        let it = map_u32_string::find(&raw mut (*this).import_export_memory_names_, &raw const memory_index);
        if op_ne___map_iterator_ddf6_ref(it, map_u32_string::end(&raw mut (*this).import_export_memory_names_)) {
            op_shl_string_ref(out, &raw const (*__map_iterator_ddf6::op_arrow(&raw const it)).second);
            MaybeAddComment(out, memory_index, index_as_comment);
            return;
        }
        op_shl_u32(op_shl_i8_ptr(out, c"$memory".as_ptr()), memory_index);
    }

    pub unsafe fn PrintGlobalName(
        this: *mut Self,
        out: *mut StringBuilder,
        global_index: u32,
        index_as_comment: NamesProvider_IndexAsComment,
    ) {
        Self::DecodeNamesIfNotYetDone(this);
        let ref_ = Get(&raw const (*(*this).name_section_names_.op_arrow()).global_names_, global_index);
        if ref_.is_set() {
            op_shl(out, b'$' as i8);
            Self::WriteRef(this, out, ref_);
            MaybeAddComment(out, global_index, index_as_comment);
            return;
        }
        let it = map_u32_string::find(&raw mut (*this).import_export_global_names_, &raw const global_index);
        if op_ne___map_iterator_ddf6_ref(it, map_u32_string::end(&raw mut (*this).import_export_global_names_)) {
            op_shl_string_ref(out, &raw const (*__map_iterator_ddf6::op_arrow(&raw const it)).second);
            MaybeAddComment(out, global_index, index_as_comment);
            return;
        }
        op_shl_u32(op_shl_i8_ptr(out, c"$global".as_ptr()), global_index);
    }

    pub unsafe fn PrintElementSegmentName(
        this: *mut Self,
        out: *mut StringBuilder,
        element_segment_index: u32,
        index_as_comment: NamesProvider_IndexAsComment,
    ) {
        Self::DecodeNamesIfNotYetDone(this);
        let ref_ =
            Get(&raw const (*(*this).name_section_names_.op_arrow()).element_segment_names_, element_segment_index);
        if ref_.is_set() {
            op_shl(out, b'$' as i8);
            Self::WriteRef(this, out, ref_);
            MaybeAddComment(out, element_segment_index, index_as_comment);
        } else {
            op_shl_u32(op_shl_i8_ptr(out, c"$elem".as_ptr()), element_segment_index);
        }
    }

    pub unsafe fn PrintDataSegmentName(
        this: *mut Self,
        out: *mut StringBuilder,
        data_segment_index: u32,
        index_as_comment: NamesProvider_IndexAsComment,
    ) {
        Self::DecodeNamesIfNotYetDone(this);
        let ref_ = Get(&raw const (*(*this).name_section_names_.op_arrow()).data_segment_names_, data_segment_index);
        if ref_.is_set() {
            op_shl(out, b'$' as i8);
            Self::WriteRef(this, out, ref_);
            MaybeAddComment(out, data_segment_index, index_as_comment);
        } else {
            op_shl_u32(op_shl_i8_ptr(out, c"$data".as_ptr()), data_segment_index);
        }
    }

    pub unsafe fn PrintFieldName(
        this: *mut Self,
        out: *mut StringBuilder,
        struct_index: u32,
        field_index: u32,
        index_as_comment: NamesProvider_IndexAsComment,
    ) {
        Self::DecodeNamesIfNotYetDone(this);
        let ref_ = Get_IndirectNameMap_ref(
            &raw const (*(*this).name_section_names_.op_arrow()).field_names_,
            struct_index,
            field_index,
        );
        if ref_.is_set() {
            op_shl(out, b'$' as i8);
            Self::WriteRef(this, out, ref_);
            MaybeAddComment(out, field_index, index_as_comment);
            return;
        }
        op_shl_u32(op_shl_i8_ptr(out, c"$field".as_ptr()), field_index);
    }

    pub unsafe fn PrintTagName(
        this: *mut Self,
        out: *mut StringBuilder,
        tag_index: u32,
        index_as_comment: NamesProvider_IndexAsComment,
    ) {
        Self::DecodeNamesIfNotYetDone(this);
        let ref_ = Get(&raw const (*(*this).name_section_names_.op_arrow()).tag_names_, tag_index);
        if ref_.is_set() {
            op_shl(out, b'$' as i8);
            Self::WriteRef(this, out, ref_);
            MaybeAddComment(out, tag_index, index_as_comment);
            return;
        }
        let it = map_u32_string::find(&raw mut (*this).import_export_tag_names_, &raw const tag_index);
        if op_ne___map_iterator_ddf6_ref(it, map_u32_string::end(&raw mut (*this).import_export_tag_names_)) {
            op_shl_string_ref(out, &raw const (*__map_iterator_ddf6::op_arrow(&raw const it)).second);
            MaybeAddComment(out, tag_index, index_as_comment);
            return;
        }
        op_shl_u32(op_shl_i8_ptr(out, c"$tag".as_ptr()), tag_index);
    }

    pub unsafe fn PrintHeapType(this: *mut Self, out: *mut StringBuilder, type_: HeapType) {
        if type_.base.has_index() {
            if type_.base.is_exact() {
                op_shl_i8_ptr(out, c"exact ".as_ptr());
            }
            Self::PrintTypeName_ModuleTypeIndex(this, out, type_.ref_index(), Self::kDontPrintIndex);
        } else {
            {
                rt::temp!(t_1, string);
                HeapType::name(t_1.p(), &raw const type_);
                op_shl_string_ref(out, t_1.live())
            };
        }
    }

    pub unsafe fn PrintValueType(this: *mut Self, out: *mut StringBuilder, type_: ValueType) {
        if type_.base.has_index() {
            op_shl_i8_ptr(out, if type_.base.is_nullable() { c"(ref null ".as_ptr() } else { c"(ref ".as_ptr() });
            if type_.base.is_exact() {
                op_shl_i8_ptr(out, c"exact ".as_ptr());
            }
            Self::PrintTypeName_ModuleTypeIndex(this, out, type_.ref_index(), Self::kDontPrintIndex);
            op_shl(out, b')' as i8);
        } else {
            {
                rt::temp!(t_1, string);
                ValueTypeBase::name(t_1.p(), &raw const type_.base);
                op_shl_string_ref(out, t_1.live())
            };
        }
    }
}

pub unsafe fn StringMapSize(map: *const map_u32_string) -> usize {
    let mut result = ContentSize_u32_string(map);
    let mut begin_1 = map_u32_string::begin(map);
    let end_1 = map_u32_string::end_const(map);
    while op_ne___map_const_iterator_9dff_ref(begin_1, end_1) {
        let entry: *const pair_const_u32_string = __map_const_iterator_9dff::op_deref(&raw const begin_1);
        result = result.wrapping_add(string::size(&raw const (*entry).second));
        __map_const_iterator_9dff::op_inc(&raw mut begin_1);
    }
    result
}

impl NamesProvider {
    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        let mut result: usize = size_of::<Self>();
        {
            let _lock = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex_));
            if (*this).name_section_names_.to_bool() {
                let names: *mut DecodedNameSection = (*this).name_section_names_.get();
                result = result
                    .wrapping_add(IndirectNameMap::EstimateCurrentMemoryConsumption(&raw const (*names).local_names_));
                result = result
                    .wrapping_add(IndirectNameMap::EstimateCurrentMemoryConsumption(&raw const (*names).label_names_));
                result =
                    result.wrapping_add(NameMap::EstimateCurrentMemoryConsumption(&raw const (*names).type_names_));
                result =
                    result.wrapping_add(NameMap::EstimateCurrentMemoryConsumption(&raw const (*names).table_names_));
                result =
                    result.wrapping_add(NameMap::EstimateCurrentMemoryConsumption(&raw const (*names).memory_names_));
                result =
                    result.wrapping_add(NameMap::EstimateCurrentMemoryConsumption(&raw const (*names).global_names_));
                result = result.wrapping_add(NameMap::EstimateCurrentMemoryConsumption(
                    &raw const (*names).element_segment_names_,
                ));
                result = result
                    .wrapping_add(NameMap::EstimateCurrentMemoryConsumption(&raw const (*names).data_segment_names_));
                result = result
                    .wrapping_add(IndirectNameMap::EstimateCurrentMemoryConsumption(&raw const (*names).field_names_));
                result = result.wrapping_add(NameMap::EstimateCurrentMemoryConsumption(&raw const (*names).tag_names_));
            }
            result = result.wrapping_add(StringMapSize(&raw const (*this).import_export_function_names_));
            result = result.wrapping_add(StringMapSize(&raw const (*this).import_export_table_names_));
            result = result.wrapping_add(StringMapSize(&raw const (*this).import_export_memory_names_));
            result = result.wrapping_add(StringMapSize(&raw const (*this).import_export_global_names_));
            result = result.wrapping_add(StringMapSize(&raw const (*this).import_export_tag_names_));
        }
        if (*v8_flags.p()).trace_wasm_offheap_memory.to_bool() {
            PrintF(c"NamesProvider: %zu\n".as_ptr(), rt::va!(result));
        }
        result
    }
}

impl CanonicalTypeNamesProvider {
    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex_));
        let mut result: usize = size_of::<*const Self>().wrapping_add((*this).payload_size_estimate_);
        result = result.wrapping_add(
            vector_UniqueArray_i8::capacity(&raw const (*this).type_names_).wrapping_mul(size_of::<UniqueArray_i8>()),
        );
        result = result.wrapping_add(ContentSize_u32_vector_UniqueArray_i8(&raw const (*this).field_names_));
        let mut begin_1 = map_u32_vector_UniqueArray_i8::begin(&raw const (*this).field_names_);
        let end_1 = map_u32_vector_UniqueArray_i8::end_const(&raw const (*this).field_names_);
        while op_ne___map_const_iterator_3efa_ref(begin_1, end_1) {
            let entry: *const pair_const_u32_vector_UniqueArray_i8 =
                __map_const_iterator_3efa::op_deref(&raw const begin_1);
            let vec: *const vector_UniqueArray_i8 = &raw const (*entry).second;
            result =
                result.wrapping_add(vector_UniqueArray_i8::capacity(vec).wrapping_mul(size_of::<UniqueArray_i8>()));
            __map_const_iterator_3efa::op_inc(&raw mut begin_1);
        }
        if (*v8_flags.p()).trace_wasm_offheap_memory.to_bool() {
            PrintF(c"CanonicalTypeNamesProvider: %zu\n".as_ptr(), rt::va!(result));
        }
        result
    }

    pub unsafe fn DecodeNameSections(this: *mut Self) { WasmEngine::DecodeAllNameSections(GetWasmEngine(), this); }

    pub unsafe fn DecodeNames(this: *mut Self, native_module: *mut NativeModule) {
        // If the NativeModule is still under construction, skip it for now.
        if !NativeModule::HasWireBytes(native_module) {
            return;
        }
        let module = NativeModule::module(native_module);
        if __atomic_base_bool_0::to_bool(&raw const (*(module as *mut WasmModule)).canonical_typenames_decoded.base) {
            return;
        }
        atomic_bool::op_assign(&raw mut (*(module as *mut WasmModule)).canonical_typenames_decoded, true);
        let wire_bytes = NativeModule::wire_bytes(native_module);
        let name_section = (*module).name_section;
        if name_section.is_empty() {
            return;
        }
        // The caller of this function holds a lock on the WasmEngine's mutex,
        // so we can rely on the number of known canonical types not changing
        // concurrently.
        vector_UniqueArray_i8::resize(
            &raw mut (*this).type_names_,
            TypeCanonicalizer::GetCurrentNumberOfTypes(GetTypeCanonicalizer()),
        );
        let mut added_size: usize = 0;
        DecodeCanonicalTypeNames(
            wire_bytes,
            module,
            &raw mut (*this).type_names_,
            &raw mut (*this).field_names_,
            &raw mut added_size,
        );
        (*this).payload_size_estimate_ = (*this).payload_size_estimate_.wrapping_add(added_size);
    }

    pub unsafe fn PrintTypeName(
        this: *mut Self,
        out: *mut StringBuilder,
        type_index: CanonicalTypeIndex,
        index_as_comment: NamesProvider_IndexAsComment,
    ) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let index = type_index.base.index;
        if index as usize >= vector_UniqueArray_i8::size(&raw const (*this).type_names_)
            || UniqueArray_i8::empty(vector_UniqueArray_i8::op_index(&raw mut (*this).type_names_, index as usize))
        {
            Self::DecodeNameSections(this);
        }
        // {index} should now always be in range, but let's be robust towards
        // invalid parameter values.
        if index as usize >= vector_UniqueArray_i8::size(&raw const (*this).type_names_)
            || UniqueArray_i8::empty(vector_UniqueArray_i8::op_index(&raw mut (*this).type_names_, index as usize))
        {
            op_shl_u32(op_shl_i8_ptr(out, c"$canon".as_ptr()), index);
            return;
        }
        let name: *mut UniqueArray_i8 = vector_UniqueArray_i8::op_index(&raw mut (*this).type_names_, index as usize);
        op_shl(out, b'$' as i8);
        StringBuilder::write(out, UniqueArray_i8::data(name), UniqueArray_i8::size(name));
        MaybeAddComment(out, index, index_as_comment);
    }

    pub unsafe fn PrintValueType(this: *mut Self, out: *mut StringBuilder, type_: CanonicalValueType) {
        if type_.base.has_index() {
            op_shl_i8_ptr(out, if type_.base.is_nullable() { c"(ref null ".as_ptr() } else { c"(ref ".as_ptr() });
            if type_.base.is_exact() {
                op_shl_i8_ptr(out, c"exact ".as_ptr());
            }
            Self::PrintTypeName(this, out, type_.ref_index(), NamesProvider::kDontPrintIndex);
            op_shl(out, b')' as i8);
        } else {
            {
                rt::temp!(t_1, string);
                ValueTypeBase::name(t_1.p(), &raw const type_.base);
                op_shl_string_ref(out, t_1.live())
            };
        }
    }

    pub unsafe fn PrintFieldName(
        this: *mut Self,
        out: *mut StringBuilder,
        struct_index: CanonicalTypeIndex,
        field_index: u32,
    ) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let index = struct_index.base.index;
        if index as usize >= vector_UniqueArray_i8::size(&raw const (*this).type_names_) {
            Self::DecodeNameSections(this);
        }
        let per_type = map_u32_vector_UniqueArray_i8::find(&raw mut (*this).field_names_, &raw const index);
        if op_ne___map_iterator_0cae_ref(per_type, map_u32_vector_UniqueArray_i8::end(&raw mut (*this).field_names_)) {
            let field_names: *mut vector_UniqueArray_i8 =
                &raw mut (*__map_iterator_0cae::op_arrow(&raw const per_type)).second;
            if (field_index as usize) < vector_UniqueArray_i8::size(field_names)
                && !UniqueArray_i8::empty(vector_UniqueArray_i8::op_index(field_names, field_index as usize))
            {
                let name: *const UniqueArray_i8 = vector_UniqueArray_i8::op_index(field_names, field_index as usize);
                op_shl(out, b'$' as i8);
                StringBuilder::write(out, UniqueArray_i8::data(name), UniqueArray_i8::size(name));
                return;
            }
        }
        op_shl_u32(op_shl_i8_ptr(out, c"$field".as_ptr()), field_index);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamesProvider {
    // Lazy loading must guard against concurrent modifications from multiple
    // {WasmModuleObject}s.
    pub mutex_: Mutex,
    pub has_decoded_: bool,
    pub has_computed_function_import_names_: bool,
    pub has_computed_import_names_: bool,
    pub module_: *const WasmModule,
    pub wire_bytes_: Vector_const_u8,
    pub name_section_names_: unique_ptr_DecodedNameSection,
    pub import_export_function_names_: map_u32_string,
    pub import_export_table_names_: map_u32_string,
    pub import_export_memory_names_: map_u32_string,
    pub import_export_global_names_: map_u32_string,
    pub import_export_tag_names_: map_u32_string,
}

impl rt::Destroy for NamesProvider {
    #[inline(always)]
    unsafe fn destroy(this: *mut NamesProvider) { NamesProvider::dtor(this) }
}

// {kWasmInternal}: only return raw name from name section.
// {kDevTools}: prepend '$', use import/export names as fallback,
// or "$funcN" as default.
pub type NamesProvider_FunctionNamesBehavior = bool;
impl NamesProvider {
    pub const kWasmInternal: NamesProvider_FunctionNamesBehavior = false;
    pub const kDevTools: NamesProvider_FunctionNamesBehavior = true;
}

pub type NamesProvider_IndexAsComment = bool;
impl NamesProvider {
    pub const kDontPrintIndex: NamesProvider_IndexAsComment = false;
    pub const kIndexAsComment: NamesProvider_IndexAsComment = true;

    #[inline]
    pub unsafe fn PrintTypeName_ModuleTypeIndex(
        this: *mut Self,
        out: *mut StringBuilder,
        type_index: ModuleTypeIndex,
        index_as_comment: NamesProvider_IndexAsComment,
    ) {
        Self::PrintTypeName(this, out, type_index.base.index, index_as_comment);
    }
}

// Specialized version for canonical type names.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalTypeNamesProvider {
    pub type_names_: vector_UniqueArray_i8,
    pub field_names_: map_u32_vector_UniqueArray_i8,
    pub mutex_: Mutex,
    pub payload_size_estimate_: usize,
}

impl CanonicalTypeNamesProvider {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Mutex::dtor(&raw mut (*this).mutex_);
        map_u32_vector_UniqueArray_i8::dtor(&raw mut (*this).field_names_);
        vector_UniqueArray_i8::dtor(&raw mut (*this).type_names_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).type_names_ = vector_UniqueArray_i8::new();
        map_u32_vector_UniqueArray_i8::ctor(&raw mut (*this).field_names_);
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).payload_size_estimate_ = 0;
    }
}
