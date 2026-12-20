// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/names-provider.cc, src/wasm/names-provider.h

use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr_atomic_d82f7};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_DecodedNameSection;
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __tree_const_iterator_14ea, __tree_const_iterator_61d0, __tree_iterator_2329,
    __tree_iterator_8dfa, __tree_node_0f1e,
};
use crate::lib::__utility::pair::pair_const_u32_string;
use crate::lib::__vector::vector::{vector_UniqueArray_i8, vector_WasmExport, vector_WasmImport, vector_u16};
use crate::lib::map::{
    __Cr_op_ne_T_T_02a41, __Cr_op_ne_T_T_c0603, __map_const_iterator, __map_iterator, map_u32_string,
    map_u32_vector_UniqueArray_i8,
};
use crate::lib::string::basic_string;
use crate::opaque::__value_type_u32_string;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::flags::flags::v8_flags;
use crate::src::strings::unicode_decoder::{DecoderTraits_Utf8Decoder, Utf8Decoder, Utf8DecoderBase};
use crate::src::utils::utils::PrintF;
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::module_decoder::{DecodeCanonicalTypeNames, DecodedNameSection};
use crate::src::wasm::std_object_sizes::ContentSize_40;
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
    AdaptiveMap, LazilyGeneratedNames, ModuleWireBytes, WasmExport, WasmImport, WasmModule, WireBytesRef,
};

impl NamesProvider {
    pub unsafe fn ctor(this: *mut Self, module: *const WasmModule, wire_bytes: base_Vector_d161b<u8>) {
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).has_decoded_ = false;
        (*this).has_computed_function_import_names_ = false;
        (*this).has_computed_import_names_ = false;
        (*this).module_ = module;
        (*this).wire_bytes_ = wire_bytes;
        (*this).name_section_names_ = unique_ptr_DecodedNameSection::new_157();
        map_u32_string::ctor(&raw mut (*this).import_export_function_names_);
        map_u32_string::ctor(&raw mut (*this).import_export_table_names_);
        map_u32_string::ctor(&raw mut (*this).import_export_memory_names_);
        map_u32_string::ctor(&raw mut (*this).import_export_global_names_);
        map_u32_string::ctor(&raw mut (*this).import_export_tag_names_);
    }

    pub unsafe fn dtor(this: *mut Self) {
        map_u32_string::__Cr_dtor_36a41(&raw mut (*this).import_export_tag_names_);
        map_u32_string::__Cr_dtor_36a41(&raw mut (*this).import_export_global_names_);
        map_u32_string::__Cr_dtor_36a41(&raw mut (*this).import_export_memory_names_);
        map_u32_string::__Cr_dtor_36a41(&raw mut (*this).import_export_table_names_);
        map_u32_string::__Cr_dtor_36a41(&raw mut (*this).import_export_function_names_);
        unique_ptr_DecodedNameSection::__Cr_dtor_6ee55(&raw mut (*this).name_section_names_);
        Mutex::dtor(&raw mut (*this).mutex_);
    }

    pub unsafe fn DecodeNamesIfNotYetDone(this: *mut Self) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if (*this).has_decoded_ {
            return;
        }
        (*this).has_decoded_ = true;
        let p_1 = rt::operator_new(size_of::<DecodedNameSection>()) as *mut DecodedNameSection;
        DecodedNameSection::ctor(p_1, (*this).wire_bytes_, (*(*this).module_).name_section);
        unique_ptr_DecodedNameSection::reset_DecodedNameSection_ptr(&raw mut (*this).name_section_names_, p_1);
        Self::ComputeNamesFromImportsExports(this);
    }

    /// Function names are generally handled separately from other names; in
    /// particular we support decoding function names without decoding any other
    /// names, in which case also computing fallback names from imports and exports
    /// must happen separately.
    pub unsafe fn ComputeFunctionNamesFromImportsExports(this: *mut Self) {
        (*this).has_computed_function_import_names_ = true;
        // When tracing streaming compilations, we might not yet have wire bytes.
        if (*this).wire_bytes_.empty() {
            return;
        }
        for import in rt::each(
            vector_WasmImport::begin_const(&raw const (*(*this).module_).import_table).__i_,
            vector_WasmImport::end_const(&raw const (*(*this).module_).import_table).__i_,
        ) {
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
        for ex in rt::each(
            vector_WasmExport::begin_const(&raw const (*(*this).module_).export_table).__i_,
            vector_WasmExport::end_const(&raw const (*(*this).module_).export_table).__i_,
        ) {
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
        for import in rt::values(
            vector_WasmImport::begin_const(&raw const (*(*this).module_).import_table).__i_,
            vector_WasmImport::end_const(&raw const (*(*this).module_).import_table).__i_,
        ) {
            match import.kind {
                kExternalFunction | kExternalExactFunction => {
                    // Functions are handled separately.
                }
                kExternalTable => {
                    if AdaptiveMap::<WireBytesRef>::Has(
                        &raw const (*(*this).name_section_names_.op_arrow()).table_names_,
                        import.index,
                    ) {
                        continue;
                    }
                    Self::ComputeImportName(this, &raw const import, &raw mut (*this).import_export_table_names_);
                }
                kExternalMemory => {
                    if AdaptiveMap::<WireBytesRef>::Has(
                        &raw const (*(*this).name_section_names_.op_arrow()).memory_names_,
                        import.index,
                    ) {
                        continue;
                    }
                    Self::ComputeImportName(this, &raw const import, &raw mut (*this).import_export_memory_names_);
                }
                kExternalGlobal => {
                    if AdaptiveMap::<WireBytesRef>::Has(
                        &raw const (*(*this).name_section_names_.op_arrow()).global_names_,
                        import.index,
                    ) {
                        continue;
                    }
                    Self::ComputeImportName(this, &raw const import, &raw mut (*this).import_export_global_names_);
                }
                kExternalTag => {
                    if AdaptiveMap::<WireBytesRef>::Has(
                        &raw const (*(*this).name_section_names_.op_arrow()).tag_names_,
                        import.index,
                    ) {
                        continue;
                    }
                    Self::ComputeImportName(this, &raw const import, &raw mut (*this).import_export_tag_names_);
                }
                _ => {}
            }
        }
        for ex in rt::each(
            vector_WasmExport::begin_const(&raw const (*(*this).module_).export_table).__i_,
            vector_WasmExport::end_const(&raw const (*(*this).module_).export_table).__i_,
        ) {
            match (*ex).kind {
                kExternalFunction | kExternalExactFunction => {
                    // Functions are handled separately.
                }
                kExternalTable => {
                    if AdaptiveMap::<WireBytesRef>::Has(
                        &raw const (*(*this).name_section_names_.op_arrow()).table_names_,
                        (*ex).index,
                    ) {
                        continue;
                    }
                    Self::ComputeExportName(this, ex, &raw mut (*this).import_export_table_names_);
                }
                kExternalMemory => {
                    if AdaptiveMap::<WireBytesRef>::Has(
                        &raw const (*(*this).name_section_names_.op_arrow()).memory_names_,
                        (*ex).index,
                    ) {
                        continue;
                    }
                    Self::ComputeExportName(this, ex, &raw mut (*this).import_export_memory_names_);
                }
                kExternalGlobal => {
                    if AdaptiveMap::<WireBytesRef>::Has(
                        &raw const (*(*this).name_section_names_.op_arrow()).global_names_,
                        (*ex).index,
                    ) {
                        continue;
                    }
                    Self::ComputeExportName(this, ex, &raw mut (*this).import_export_global_names_);
                }
                kExternalTag => {
                    if AdaptiveMap::<WireBytesRef>::Has(
                        &raw const (*(*this).name_section_names_.op_arrow()).tag_names_,
                        (*ex).index,
                    ) {
                        continue;
                    }
                    Self::ComputeExportName(this, ex, &raw mut (*this).import_export_tag_names_);
                }
                _ => {}
            }
        }
    }
}

/// Any disallowed characters get replaced with '_'. Reference:
/// https://webassembly.github.io/spec/core/text/values.html#text-id
pub static kIdentifierChar: rt::Const<[i8; 96]> = rt::Const::new(rt::chars(
    b"_!_#$%&'__*+_-./0123456789:_<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ_\\_^_`abcdefghijklmnopqrstuvwxyz_|_~_",
));

/// To match legacy wasmparser behavior, we emit one '_' per invalid UTF16
/// code unit.
/// We could decide that we don't care much how exactly non-ASCII names are
/// rendered and simplify this to "one '_' per invalid UTF8 byte".
pub unsafe fn SanitizeUnicodeName(out: *mut StringBuilder, utf8_src: *const u8, length: usize) {
    if length == 0 {
        // Illegal nullptrs arise below when length == 0.
        return;
    }
    let utf8_data = base_Vector_d161b::<u8>::new_T_usize(utf8_src, length);
    rt::local!(decoder, Utf8Decoder);
    Utf8Decoder::ctor(decoder, utf8_data);
    rt::local!(utf16, vector_u16);
    vector_u16::__Cr_ctor_usize_1bd8b(utf16, (*decoder).base.utf16_length() as usize);
    let _utf16 = rt::guard(utf16);
    Utf8DecoderBase::<Utf8Decoder>::Decode_u16_ptr::<{ DecoderTraits_Utf8Decoder::kAllowIncompleteSequences }>(
        decoder as *mut Utf8DecoderBase<Utf8Decoder>,
        vector_u16::data(utf16),
        utf8_data,
    );
    for c in rt::values(vector_u16::begin(utf16).__i_, vector_u16::end(utf16).__i_) {
        if c < 32 || c >= 127 {
            op_shl(out, b'_' as i8);
        } else {
            op_shl(out, *(kIdentifierChar.p() as *const i8).offset((c as i32).wrapping_sub(32) as isize));
        }
    }
}

impl NamesProvider {
    pub unsafe fn ComputeImportName(this: *mut Self, import: *const WasmImport, target: *mut map_u32_string) {
        let mod_start = (*this).wire_bytes_.begin().offset((*import).module_name.offset() as isize);
        let mod_length = (*import).module_name.length() as usize;
        let field_start = (*this).wire_bytes_.begin().offset((*import).field_name.offset() as isize);
        let field_length = (*import).field_name.length() as usize;
        rt::local!(buffer, StringBuilder);
        StringBuilder::ctor(buffer);
        let _buffer = rt::guard(buffer);
        op_shl(buffer, b'$' as i8);
        SanitizeUnicodeName(buffer, mod_start, mod_length);
        op_shl(buffer, b'.' as i8);
        SanitizeUnicodeName(buffer, field_start, field_length);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_i8_ptr(
                t_1.p(),
                StringBuilder::start(buffer),
                StringBuilder::length(buffer),
                rt::zeroed!(allocator<i8>),
            );
            let a_2 = t_1.live();
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
                map_u32_string::__Cr_op_index_u32_ref_5dbd2(target, &raw const (*import).index),
                a_2,
            );
        }
    }

    pub unsafe fn ComputeExportName(this: *mut Self, ex: *const WasmExport, target: *mut map_u32_string) {
        if __Cr_op_ne_T_T_c0603::<
            u32,
            basic_string<i8>,
            __Cr___tree_node_c55ed<__value_type_u32_string, pair_const_u32_string>,
        >(
            map_u32_string::__Cr_find_u32_ref_e78ad(target, &raw const (*ex).index),
            map_u32_string::end::<__Cr___tree_node_c55ed<__value_type_u32_string, pair_const_u32_string>>(target),
        ) {
            return;
        }
        let length = (*ex).name.length() as usize;
        if length == 0 {
            return;
        }
        rt::local!(buffer, StringBuilder);
        StringBuilder::ctor(buffer);
        let _buffer = rt::guard(buffer);
        op_shl(buffer, b'$' as i8);
        SanitizeUnicodeName(buffer, (*this).wire_bytes_.begin().offset((*ex).name.offset() as isize), length);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_i8_ptr(
                t_1.p(),
                StringBuilder::start(buffer),
                StringBuilder::length(buffer),
                rt::zeroed!(allocator<i8>),
            );
            let a_2 = t_1.live();
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
                map_u32_string::__Cr_op_index_u32_ref_5dbd2(target, &raw const (*ex).index),
                a_2,
            );
        }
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
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            if !(*this).has_computed_function_import_names_ {
                Self::ComputeFunctionNamesFromImportsExports(this);
            }
        }
        let it = map_u32_string::__Cr_find_u32_ref_e78ad(
            &raw mut (*this).import_export_function_names_,
            &raw const function_index,
        );
        if __Cr_op_ne_T_T_c0603::<
            u32,
            basic_string<i8>,
            __Cr___tree_node_c55ed<__value_type_u32_string, pair_const_u32_string>,
        >(
            it,
            map_u32_string::end::<__Cr___tree_node_c55ed<__value_type_u32_string, pair_const_u32_string>>(
                &raw mut (*this).import_export_function_names_,
            ),
        ) {
            op_shl_string_ref(
                out,
                &raw const (*__map_iterator::<__tree_iterator_2329>::__Cr_op_arrow_const_f7497(&raw const it)).second,
            );
            MaybeAddComment(out, function_index, index_as_comment);
        } else {
            op_shl_u32(op_shl_i8_ptr(out, c"$func".as_ptr()), function_index);
        }
    }
}

pub unsafe fn Get(map: *const AdaptiveMap<WireBytesRef>, index: u32) -> WireBytesRef {
    let result = AdaptiveMap::<WireBytesRef>::wasm_Get_u32_const_cd0f9(map, index);
    if result.is_null() {
        return WireBytesRef::new();
    }
    *result
}

pub unsafe fn Get_IndirectNameMap_ref(
    map: *const AdaptiveMap<AdaptiveMap<WireBytesRef>>,
    outer_index: u32,
    inner_index: u32,
) -> WireBytesRef {
    let inner = AdaptiveMap::<AdaptiveMap<WireBytesRef>>::wasm_Get_u32_const_7e863(map, outer_index);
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
        let it = map_u32_string::__Cr_find_u32_ref_e78ad(
            &raw mut (*this).import_export_table_names_,
            &raw const table_index,
        );
        if __Cr_op_ne_T_T_c0603::<
            u32,
            basic_string<i8>,
            __Cr___tree_node_c55ed<__value_type_u32_string, pair_const_u32_string>,
        >(
            it,
            map_u32_string::end::<__Cr___tree_node_c55ed<__value_type_u32_string, pair_const_u32_string>>(
                &raw mut (*this).import_export_table_names_,
            ),
        ) {
            op_shl_string_ref(
                out,
                &raw const (*__map_iterator::<__tree_iterator_2329>::__Cr_op_arrow_const_f7497(&raw const it)).second,
            );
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
        let it = map_u32_string::__Cr_find_u32_ref_e78ad(
            &raw mut (*this).import_export_memory_names_,
            &raw const memory_index,
        );
        if __Cr_op_ne_T_T_c0603::<
            u32,
            basic_string<i8>,
            __Cr___tree_node_c55ed<__value_type_u32_string, pair_const_u32_string>,
        >(
            it,
            map_u32_string::end::<__Cr___tree_node_c55ed<__value_type_u32_string, pair_const_u32_string>>(
                &raw mut (*this).import_export_memory_names_,
            ),
        ) {
            op_shl_string_ref(
                out,
                &raw const (*__map_iterator::<__tree_iterator_2329>::__Cr_op_arrow_const_f7497(&raw const it)).second,
            );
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
        let it = map_u32_string::__Cr_find_u32_ref_e78ad(
            &raw mut (*this).import_export_global_names_,
            &raw const global_index,
        );
        if __Cr_op_ne_T_T_c0603::<
            u32,
            basic_string<i8>,
            __Cr___tree_node_c55ed<__value_type_u32_string, pair_const_u32_string>,
        >(
            it,
            map_u32_string::end::<__Cr___tree_node_c55ed<__value_type_u32_string, pair_const_u32_string>>(
                &raw mut (*this).import_export_global_names_,
            ),
        ) {
            op_shl_string_ref(
                out,
                &raw const (*__map_iterator::<__tree_iterator_2329>::__Cr_op_arrow_const_f7497(&raw const it)).second,
            );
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
        let it =
            map_u32_string::__Cr_find_u32_ref_e78ad(&raw mut (*this).import_export_tag_names_, &raw const tag_index);
        if __Cr_op_ne_T_T_c0603::<
            u32,
            basic_string<i8>,
            __Cr___tree_node_c55ed<__value_type_u32_string, pair_const_u32_string>,
        >(
            it,
            map_u32_string::end::<__Cr___tree_node_c55ed<__value_type_u32_string, pair_const_u32_string>>(
                &raw mut (*this).import_export_tag_names_,
            ),
        ) {
            op_shl_string_ref(
                out,
                &raw const (*__map_iterator::<__tree_iterator_2329>::__Cr_op_arrow_const_f7497(&raw const it)).second,
            );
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
                rt::temp!(t_1, basic_string<i8>);
                HeapType::name(t_1.p(), &raw const type_);
                op_shl_string_ref(out, t_1.live());
            }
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
                rt::temp!(t_1, basic_string<i8>);
                ValueTypeBase::name(t_1.p(), &raw const type_.base);
                op_shl_string_ref(out, t_1.live());
            }
        }
    }
}

pub unsafe fn StringMapSize(map: *const map_u32_string) -> usize {
    let mut result = ContentSize_40::<u32, basic_string<i8>>(map);
    let mut begin_1 =
        map_u32_string::begin_const::<__Cr___tree_node_c55ed<__value_type_u32_string, pair_const_u32_string>>(map);
    let end_1 =
        map_u32_string::end_const::<__Cr___tree_node_c55ed<__value_type_u32_string, pair_const_u32_string>>(map);
    while __Cr_op_ne_T_T_02a41::<
        u32,
        basic_string<i8>,
        __Cr___tree_node_c55ed<__value_type_u32_string, pair_const_u32_string>,
    >(begin_1, end_1)
    {
        let entry = __map_const_iterator::<__tree_const_iterator_14ea>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
        result = result.wrapping_add(<basic_string<i8>>::__Cr_size_const_a6eef(&raw const (*entry).second));
        __map_const_iterator::<__tree_const_iterator_14ea>::op_inc(&raw mut begin_1);
    }
    result
}

impl NamesProvider {
    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        let mut result: usize = size_of::<Self>();
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex_));
            if (*this).name_section_names_.to_bool() {
                let names = (*this).name_section_names_.get();
                result = result.wrapping_add(
                    AdaptiveMap::<AdaptiveMap<WireBytesRef>>::wasm_EstimateCurrentMemoryConsumption_const_2255d(
                        &raw const (*names).local_names_,
                    ),
                );
                result = result.wrapping_add(
                    AdaptiveMap::<AdaptiveMap<WireBytesRef>>::wasm_EstimateCurrentMemoryConsumption_const_2255d(
                        &raw const (*names).label_names_,
                    ),
                );
                result = result.wrapping_add(
                    AdaptiveMap::<WireBytesRef>::wasm_EstimateCurrentMemoryConsumption_const_f1978(
                        &raw const (*names).type_names_,
                    ),
                );
                result = result.wrapping_add(
                    AdaptiveMap::<WireBytesRef>::wasm_EstimateCurrentMemoryConsumption_const_f1978(
                        &raw const (*names).table_names_,
                    ),
                );
                result = result.wrapping_add(
                    AdaptiveMap::<WireBytesRef>::wasm_EstimateCurrentMemoryConsumption_const_f1978(
                        &raw const (*names).memory_names_,
                    ),
                );
                result = result.wrapping_add(
                    AdaptiveMap::<WireBytesRef>::wasm_EstimateCurrentMemoryConsumption_const_f1978(
                        &raw const (*names).global_names_,
                    ),
                );
                result = result.wrapping_add(
                    AdaptiveMap::<WireBytesRef>::wasm_EstimateCurrentMemoryConsumption_const_f1978(
                        &raw const (*names).element_segment_names_,
                    ),
                );
                result = result.wrapping_add(
                    AdaptiveMap::<WireBytesRef>::wasm_EstimateCurrentMemoryConsumption_const_f1978(
                        &raw const (*names).data_segment_names_,
                    ),
                );
                result = result.wrapping_add(
                    AdaptiveMap::<AdaptiveMap<WireBytesRef>>::wasm_EstimateCurrentMemoryConsumption_const_2255d(
                        &raw const (*names).field_names_,
                    ),
                );
                result = result.wrapping_add(
                    AdaptiveMap::<WireBytesRef>::wasm_EstimateCurrentMemoryConsumption_const_f1978(
                        &raw const (*names).tag_names_,
                    ),
                );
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
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex_));
        let mut result: usize = size_of::<*const Self>().wrapping_add((*this).payload_size_estimate_);
        result = result.wrapping_add(
            vector_UniqueArray_i8::capacity(&raw const (*this).type_names_).wrapping_mul(size_of::<UniqueArray<i8>>()),
        );
        result = result.wrapping_add(ContentSize_40::<u32, vector_UniqueArray_i8>(&raw const (*this).field_names_));
        let mut begin_1 =
            map_u32_vector_UniqueArray_i8::begin_const::<__tree_node_0f1e>(&raw const (*this).field_names_);
        let end_1 = map_u32_vector_UniqueArray_i8::end_const::<__tree_node_0f1e>(&raw const (*this).field_names_);
        while __Cr_op_ne_T_T_02a41::<u32, vector_UniqueArray_i8, __tree_node_0f1e>(begin_1, end_1) {
            let entry =
                __map_const_iterator::<__tree_const_iterator_61d0>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
            let vec = &raw const (*entry).second;
            result =
                result.wrapping_add(vector_UniqueArray_i8::capacity(vec).wrapping_mul(size_of::<UniqueArray<i8>>()));
            __map_const_iterator::<__tree_const_iterator_61d0>::op_inc(&raw mut begin_1);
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
        if <__Cr___atomic_base_65f19<bool>>::to_bool(
            &raw const (*(module as *mut WasmModule)).canonical_typenames_decoded.base,
        ) {
            return;
        }
        <__Cr_atomic_d82f7<bool>>::op_assign(&raw mut (*(module as *mut WasmModule)).canonical_typenames_decoded, true);
        let wire_bytes = NativeModule::wire_bytes(native_module);
        let name_section = (*module).name_section;
        if name_section.is_empty() {
            return;
        }
        // The caller of this function holds a lock on the WasmEngine's mutex,
        // so we can rely on the number of known canonical types not changing
        // concurrently.
        vector_UniqueArray_i8::__Cr_resize_usize_49da7(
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
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let index = type_index.base.index;
        if index as usize >= vector_UniqueArray_i8::size(&raw const (*this).type_names_)
            || <UniqueArray<i8>>::empty(vector_UniqueArray_i8::op_index(&raw mut (*this).type_names_, index as usize))
        {
            Self::DecodeNameSections(this);
        }
        // {index} should now always be in range, but let's be robust towards
        // invalid parameter values.
        if index as usize >= vector_UniqueArray_i8::size(&raw const (*this).type_names_)
            || <UniqueArray<i8>>::empty(vector_UniqueArray_i8::op_index(&raw mut (*this).type_names_, index as usize))
        {
            op_shl_u32(op_shl_i8_ptr(out, c"$canon".as_ptr()), index);
            return;
        }
        let name = vector_UniqueArray_i8::op_index(&raw mut (*this).type_names_, index as usize);
        op_shl(out, b'$' as i8);
        StringBuilder::write(out, <UniqueArray<i8>>::data(name), <UniqueArray<i8>>::size(name));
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
                rt::temp!(t_1, basic_string<i8>);
                ValueTypeBase::name(t_1.p(), &raw const type_.base);
                op_shl_string_ref(out, t_1.live());
            }
        }
    }

    pub unsafe fn PrintFieldName(
        this: *mut Self,
        out: *mut StringBuilder,
        struct_index: CanonicalTypeIndex,
        field_index: u32,
    ) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let index = struct_index.base.index;
        if index as usize >= vector_UniqueArray_i8::size(&raw const (*this).type_names_) {
            Self::DecodeNameSections(this);
        }
        let per_type =
            map_u32_vector_UniqueArray_i8::__Cr_find_u32_ref_e78ad(&raw mut (*this).field_names_, &raw const index);
        if __Cr_op_ne_T_T_c0603::<u32, vector_UniqueArray_i8, __tree_node_0f1e>(
            per_type,
            map_u32_vector_UniqueArray_i8::end::<__tree_node_0f1e>(&raw mut (*this).field_names_),
        ) {
            let field_names =
                &raw mut (*__map_iterator::<__tree_iterator_8dfa>::__Cr_op_arrow_const_f7497(&raw const per_type))
                    .second;
            if (field_index as usize) < vector_UniqueArray_i8::size(field_names)
                && !<UniqueArray<i8>>::empty(vector_UniqueArray_i8::op_index(field_names, field_index as usize))
            {
                let name = vector_UniqueArray_i8::op_index(field_names, field_index as usize) as *const UniqueArray<i8>;
                op_shl(out, b'$' as i8);
                StringBuilder::write(out, <UniqueArray<i8>>::data(name), <UniqueArray<i8>>::size(name));
                return;
            }
        }
        op_shl_u32(op_shl_i8_ptr(out, c"$field".as_ptr()), field_index);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamesProvider {
    /// Lazy loading must guard against concurrent modifications from multiple
    /// {WasmModuleObject}s.
    pub mutex_: Mutex,
    pub has_decoded_: bool,
    pub has_computed_function_import_names_: bool,
    pub has_computed_import_names_: bool,
    pub module_: *const WasmModule,
    pub wire_bytes_: base_Vector_d161b<u8>,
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

/// {kWasmInternal}: only return raw name from name section.
/// {kDevTools}: prepend '$', use import/export names as fallback,
/// or "$funcN" as default.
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

/// Specialized version for canonical type names.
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
        map_u32_vector_UniqueArray_i8::__Cr_dtor_371e9(&raw mut (*this).field_names_);
        vector_UniqueArray_i8::__Cr_dtor_547c2(&raw mut (*this).type_names_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).type_names_ = vector_UniqueArray_i8::new();
        map_u32_vector_UniqueArray_i8::ctor(&raw mut (*this).field_names_);
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).payload_size_estimate_ = 0;
    }
}
