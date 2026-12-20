// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/names-provider.cc, src/wasm/names-provider.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::lib::atomic::{AtomicBaseBool, atomic};
use crate::lib::map::{
    MapI8UniqueArrayVector, MapStringBasicStringU32, __map_const_iterator, __map_iterator, ne, ne_tree_const_iterator,
};
use crate::lib::memory::{UniquePtrDecodedNameSection, allocator};
use crate::lib::string::basic_string;
use crate::lib::tree::{
    TreeConstIteratorU32ValueTypeI8, TreeConstIteratorU32ValueTypeString, TreeIteratorI8UniqueArrayVector,
    TreeIteratorStringBasicStringU32, TreeNodeI8UniqueArrayVector, __tree_node,
};
use crate::lib::utility::PairU32ConstString;
use crate::lib::vector::{VectorI8UniqueArrayAllocator, VectorU16Allocator, VectorWasmExport, VectorWasmImport};
use crate::opaque::ValueTypeStringBasicStringU32;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::ConstVector;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::strings::unicode_decoder::{DecoderTraitsUtf8Decoder, Utf8Decoder, Utf8DecoderBase};
use crate::src::utils::utils::print_f;
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::module_decoder::{DecodedNameSection, decode_canonical_type_names};
use crate::src::wasm::std_object_sizes::content_size_map;
use crate::src::wasm::string_builder::{StringBuilder, shl, shl_i8, shl_string, shl_u32};
use crate::src::wasm::value_type::{
    CanonicalTypeIndex, CanonicalValueType, HeapType, ModuleTypeIndex, ValueType, ValueTypeBase,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::{
    EXTERNAL_EXACT_FUNCTION, EXTERNAL_FUNCTION, EXTERNAL_GLOBAL, EXTERNAL_MEMORY, EXTERNAL_TABLE, EXTERNAL_TAG,
};
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_module::{
    AdaptiveMap, LazilyGeneratedNames, ModuleWireBytes, WasmExport, WasmImport, WasmModule, WireBytesRef,
};
use crate::third_party::utf8_decoder::utf8_decoder::Utf8DfaDecoder;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamesProvider {
    /// Lazy loading must guard against concurrent modifications from multiple
    /// {WasmModuleObject}s.
    pub mutex: Mutex,
    pub has_decoded: bool,
    pub has_computed_function_import_names: bool,
    pub has_computed_import_names: bool,
    pub module: *const WasmModule,
    pub wire_bytes: ConstVector<u8>,
    pub name_section_names: UniquePtrDecodedNameSection,
    pub import_export_function_names: MapStringBasicStringU32,
    pub import_export_table_names: MapStringBasicStringU32,
    pub import_export_memory_names: MapStringBasicStringU32,
    pub import_export_global_names: MapStringBasicStringU32,
    pub import_export_tag_names: MapStringBasicStringU32,
}

/// {kWasmInternal}: only return raw name from name section.
/// {DevTools}: prepend '$', use import/export names as fallback,
/// or "$funcN" as default.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FunctionNamesBehavior {
    WasmInternal = 0,
    DevTools = 1,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IndexAsComment {
    DontPrintIndex = 0,
    IndexAsComment = 1,
}

impl NamesProvider {
    #[inline]
    pub unsafe fn print_type_name(
        this: *mut Self,
        out: *mut StringBuilder,
        type_index: ModuleTypeIndex,
        index_as_comment: IndexAsComment,
    ) {
        Self::print_type_name_u32(this, out, type_index.base.index, index_as_comment);
    }
}

impl rt::Destroy for NamesProvider {
    #[inline(always)]
    unsafe fn destroy(this: *mut NamesProvider) { NamesProvider::destroy(this) }
}

/// Specialized version for canonical type names.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalTypeNamesProvider {
    pub type_names: VectorI8UniqueArrayAllocator,
    pub field_names: MapI8UniqueArrayVector,
    pub mutex: Mutex,
    pub payload_size_estimate: usize,
}

impl CanonicalTypeNamesProvider {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Mutex::destroy(&raw mut (*this).mutex);
        MapI8UniqueArrayVector::destroy_5(&raw mut (*this).field_names);
        VectorI8UniqueArrayAllocator::destroy_2(&raw mut (*this).type_names);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).type_names = VectorI8UniqueArrayAllocator::new();
        MapI8UniqueArrayVector::construct(&raw mut (*this).field_names);
        Mutex::construct(&raw mut (*this).mutex);
        (*this).payload_size_estimate = 0;
    }
}

impl NamesProvider {
    pub unsafe fn construct(this: *mut Self, module: *const WasmModule, wire_bytes: ConstVector<u8>) {
        Mutex::construct(&raw mut (*this).mutex);
        (*this).has_decoded = false;
        (*this).has_computed_function_import_names = false;
        (*this).has_computed_import_names = false;
        (*this).module = module;
        (*this).wire_bytes = wire_bytes;
        (*this).name_section_names = UniquePtrDecodedNameSection::new();
        MapStringBasicStringU32::construct(&raw mut (*this).import_export_function_names);
        MapStringBasicStringU32::construct(&raw mut (*this).import_export_table_names);
        MapStringBasicStringU32::construct(&raw mut (*this).import_export_memory_names);
        MapStringBasicStringU32::construct(&raw mut (*this).import_export_global_names);
        MapStringBasicStringU32::construct(&raw mut (*this).import_export_tag_names);
    }

    pub unsafe fn destroy(this: *mut Self) {
        MapStringBasicStringU32::destroy::<__tree_node<ValueTypeStringBasicStringU32, PairU32ConstString>, ()>(
            &raw mut (*this).import_export_tag_names,
        );
        MapStringBasicStringU32::destroy::<__tree_node<ValueTypeStringBasicStringU32, PairU32ConstString>, ()>(
            &raw mut (*this).import_export_global_names,
        );
        MapStringBasicStringU32::destroy::<__tree_node<ValueTypeStringBasicStringU32, PairU32ConstString>, ()>(
            &raw mut (*this).import_export_memory_names,
        );
        MapStringBasicStringU32::destroy::<__tree_node<ValueTypeStringBasicStringU32, PairU32ConstString>, ()>(
            &raw mut (*this).import_export_table_names,
        );
        MapStringBasicStringU32::destroy::<__tree_node<ValueTypeStringBasicStringU32, PairU32ConstString>, ()>(
            &raw mut (*this).import_export_function_names,
        );
        UniquePtrDecodedNameSection::destroy_2::<()>(&raw mut (*this).name_section_names);
        Mutex::destroy(&raw mut (*this).mutex);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for NamesProvider {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { NamesProvider::destroy(this) }
}

impl NamesProvider {
    pub unsafe fn decode_names_if_not_yet_done(this: *mut Self) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        if (*this).has_decoded {
            return;
        }
        (*this).has_decoded = true;
        let p = rt::operator_new(size_of::<DecodedNameSection>()) as *mut DecodedNameSection;
        DecodedNameSection::construct(p, (*this).wire_bytes, (*(*this).module).name_section);
        UniquePtrDecodedNameSection::reset::<()>(&raw mut (*this).name_section_names, p);
        Self::compute_names_from_imports_exports(this);
    }

    /// Function names are generally handled separately from other names; in
    /// particular we support decoding function names without decoding any other
    /// names, in which case also computing fallback names from imports and exports
    /// must happen separately.
    pub unsafe fn compute_function_names_from_imports_exports(this: *mut Self) {
        (*this).has_computed_function_import_names = true;
        // When tracing streaming compilations, we might not yet have wire bytes.
        if (*this).wire_bytes.empty() {
            return;
        }
        for import in rt::each(
            VectorWasmImport::begin_const(&raw const (*(*this).module).import_table).__i,
            VectorWasmImport::end_const(&raw const (*(*this).module).import_table).__i,
        ) {
            if (*import).kind != EXTERNAL_FUNCTION && (*import).kind != EXTERNAL_EXACT_FUNCTION {
                continue;
            }
            if LazilyGeneratedNames::has(
                &raw mut (*((*this).module as *mut WasmModule)).lazily_generated_names,
                (*import).index,
            ) {
                continue;
            }
            Self::compute_import_name(this, import, &raw mut (*this).import_export_function_names);
        }
        for ex in rt::each(
            VectorWasmExport::begin_const(&raw const (*(*this).module).export_table).__i,
            VectorWasmExport::end_const(&raw const (*(*this).module).export_table).__i,
        ) {
            if (*ex).kind != EXTERNAL_FUNCTION {
                continue;
            }
            if LazilyGeneratedNames::has(
                &raw mut (*((*this).module as *mut WasmModule)).lazily_generated_names,
                (*ex).index,
            ) {
                continue;
            }
            Self::compute_export_name(this, ex, &raw mut (*this).import_export_function_names);
        }
    }

    pub unsafe fn compute_names_from_imports_exports(this: *mut Self) {
        (*this).has_computed_import_names = true;
        // When tracing streaming compilations, we might not yet have wire bytes.
        if (*this).wire_bytes.empty() {
            return;
        }
        for import in rt::values(
            VectorWasmImport::begin_const(&raw const (*(*this).module).import_table).__i,
            VectorWasmImport::end_const(&raw const (*(*this).module).import_table).__i,
        ) {
            match import.kind {
                EXTERNAL_FUNCTION | EXTERNAL_EXACT_FUNCTION => {
                    // Functions are handled separately.
                }
                EXTERNAL_TABLE => {
                    if AdaptiveMap::<WireBytesRef>::has(
                        &raw const (*(*this).name_section_names.arrow()).table_names,
                        import.index,
                    ) {
                        continue;
                    }
                    Self::compute_import_name(this, &raw const import, &raw mut (*this).import_export_table_names);
                }
                EXTERNAL_MEMORY => {
                    if AdaptiveMap::<WireBytesRef>::has(
                        &raw const (*(*this).name_section_names.arrow()).memory_names,
                        import.index,
                    ) {
                        continue;
                    }
                    Self::compute_import_name(this, &raw const import, &raw mut (*this).import_export_memory_names);
                }
                EXTERNAL_GLOBAL => {
                    if AdaptiveMap::<WireBytesRef>::has(
                        &raw const (*(*this).name_section_names.arrow()).global_names,
                        import.index,
                    ) {
                        continue;
                    }
                    Self::compute_import_name(this, &raw const import, &raw mut (*this).import_export_global_names);
                }
                EXTERNAL_TAG => {
                    if AdaptiveMap::<WireBytesRef>::has(
                        &raw const (*(*this).name_section_names.arrow()).tag_names,
                        import.index,
                    ) {
                        continue;
                    }
                    Self::compute_import_name(this, &raw const import, &raw mut (*this).import_export_tag_names);
                }
                _ => {}
            }
        }
        for ex in rt::each(
            VectorWasmExport::begin_const(&raw const (*(*this).module).export_table).__i,
            VectorWasmExport::end_const(&raw const (*(*this).module).export_table).__i,
        ) {
            match (*ex).kind {
                EXTERNAL_FUNCTION | EXTERNAL_EXACT_FUNCTION => {
                    // Functions are handled separately.
                }
                EXTERNAL_TABLE => {
                    if AdaptiveMap::<WireBytesRef>::has(
                        &raw const (*(*this).name_section_names.arrow()).table_names,
                        (*ex).index,
                    ) {
                        continue;
                    }
                    Self::compute_export_name(this, ex, &raw mut (*this).import_export_table_names);
                }
                EXTERNAL_MEMORY => {
                    if AdaptiveMap::<WireBytesRef>::has(
                        &raw const (*(*this).name_section_names.arrow()).memory_names,
                        (*ex).index,
                    ) {
                        continue;
                    }
                    Self::compute_export_name(this, ex, &raw mut (*this).import_export_memory_names);
                }
                EXTERNAL_GLOBAL => {
                    if AdaptiveMap::<WireBytesRef>::has(
                        &raw const (*(*this).name_section_names.arrow()).global_names,
                        (*ex).index,
                    ) {
                        continue;
                    }
                    Self::compute_export_name(this, ex, &raw mut (*this).import_export_global_names);
                }
                EXTERNAL_TAG => {
                    if AdaptiveMap::<WireBytesRef>::has(
                        &raw const (*(*this).name_section_names.arrow()).tag_names,
                        (*ex).index,
                    ) {
                        continue;
                    }
                    Self::compute_export_name(this, ex, &raw mut (*this).import_export_tag_names);
                }
                _ => {}
            }
        }
    }
}

/// Any disallowed characters get replaced with '_'. Reference:
/// https://webassembly.github.io/spec/core/text/values.html#text-id
pub static IDENTIFIER_CHAR: rt::Const<[i8; 96]> = rt::Const::new(rt::chars(
    b"_!_#$%&'__*+_-./0123456789:_<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ_\\_^_`abcdefghijklmnopqrstuvwxyz_|_~_",
));

/// To match legacy wasmparser behavior, we emit one '_' per invalid UTF16
/// code unit.
/// We could decide that we don't care much how exactly non-ASCII names are
/// rendered and simplify this to "one '_' per invalid UTF8 byte".
pub unsafe fn sanitize_unicode_name(out: *mut StringBuilder, utf8_src: *const u8, length: usize) {
    if length == 0 {
        // Illegal nullptrs arise below when length == 0.
        return;
    }
    let utf8_data = ConstVector::<u8>::with_data(utf8_src, length);
    rt::local!(decoder = Utf8Decoder::construct(utf8_data));
    rt::object!(utf16 = VectorU16Allocator::construct((*decoder).base.utf16_length() as usize));
    Utf8DecoderBase::<Utf8Decoder>::decode_u16::<
        { Utf8DfaDecoder::ACCEPT },
        Utf8DfaDecoder,
        { DecoderTraitsUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES },
    >(decoder as *mut Utf8DecoderBase<Utf8Decoder>, VectorU16Allocator::data(utf16), utf8_data);
    for c in rt::values(VectorU16Allocator::begin(utf16).__i, VectorU16Allocator::end(utf16).__i) {
        if c < 32 || c >= 127 {
            shl_i8(out, b'_' as i8);
        } else {
            shl_i8(out, *(IDENTIFIER_CHAR.p() as *const i8).offset((c as i32 - 32) as isize));
        }
    }
}

impl NamesProvider {
    pub unsafe fn compute_import_name(
        this: *mut Self,
        import: *const WasmImport,
        target: *mut MapStringBasicStringU32,
    ) {
        let mod_start = (*this).wire_bytes.begin().offset((*import).module_name.offset() as isize);
        let mod_length = (*import).module_name.length() as usize;
        let field_start = (*this).wire_bytes.begin().offset((*import).field_name.offset() as isize);
        let field_length = (*import).field_name.length() as usize;
        rt::object!(buffer = StringBuilder::construct());
        shl_i8(buffer, b'$' as i8);
        sanitize_unicode_name(buffer, mod_start, mod_length);
        shl_i8(buffer, b'.' as i8);
        sanitize_unicode_name(buffer, field_start, field_length);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s_and_n(
                t.p(),
                StringBuilder::start(buffer),
                StringBuilder::length(buffer),
                rt::zeroed!(allocator<i8>),
            );
            let a = t.live();
            <basic_string<i8>>::assign_move(MapStringBasicStringU32::index(target, &raw const (*import).index), a);
        }
    }

    pub unsafe fn compute_export_name(this: *mut Self, ex: *const WasmExport, target: *mut MapStringBasicStringU32) {
        if ne::<u32, basic_string<i8>, __tree_node<ValueTypeStringBasicStringU32, PairU32ConstString>>(
            MapStringBasicStringU32::find(target, &raw const (*ex).index),
            MapStringBasicStringU32::end(target),
        ) {
            return;
        }
        let length = (*ex).name.length() as usize;
        if length == 0 {
            return;
        }
        rt::object!(buffer = StringBuilder::construct());
        shl_i8(buffer, b'$' as i8);
        sanitize_unicode_name(buffer, (*this).wire_bytes.begin().offset((*ex).name.offset() as isize), length);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s_and_n(
                t.p(),
                StringBuilder::start(buffer),
                StringBuilder::length(buffer),
                rt::zeroed!(allocator<i8>),
            );
            let a = t.live();
            <basic_string<i8>>::assign_move(MapStringBasicStringU32::index(target, &raw const (*ex).index), a);
        }
    }
}

#[inline(always)]
pub unsafe fn maybe_add_comment(out: *mut StringBuilder, index: u32, add_comment: bool) {
    if add_comment {
        shl(shl_u32(shl(out, c" (;".as_ptr()), index), c";)".as_ptr());
    }
}

impl NamesProvider {
    pub unsafe fn write_ref(this: *mut Self, out: *mut StringBuilder, ref_: WireBytesRef) {
        StringBuilder::write(out, (*this).wire_bytes.begin().offset(ref_.offset() as isize), ref_.length() as usize);
    }

    pub unsafe fn print_function_name(
        this: *mut Self,
        out: *mut StringBuilder,
        function_index: u32,
        behavior: FunctionNamesBehavior,
        index_as_comment: IndexAsComment,
    ) {
        // Function names are stored elsewhere, because we need to access them
        // during (streaming) compilation when the NamesProvider isn't ready yet.
        let ref_ = LazilyGeneratedNames::lookup_function_name(
            &raw mut (*((*this).module as *mut WasmModule)).lazily_generated_names,
            ModuleWireBytes::new((*this).wire_bytes),
            function_index,
        );
        if ref_.is_set() {
            if matches!(behavior, FunctionNamesBehavior::DevTools) {
                shl_i8(out, b'$' as i8);
                Self::write_ref(this, out, ref_);
                maybe_add_comment(out, function_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
            } else {
                // For WasmInternal behavior, function names don't get a `$` prefix.
                Self::write_ref(this, out, ref_);
            }
            return;
        }
        if matches!(behavior, FunctionNamesBehavior::WasmInternal) {
            return;
        }
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
            if !(*this).has_computed_function_import_names {
                Self::compute_function_names_from_imports_exports(this);
            }
        }
        let it =
            MapStringBasicStringU32::find(&raw mut (*this).import_export_function_names, &raw const function_index);
        if ne::<u32, basic_string<i8>, __tree_node<ValueTypeStringBasicStringU32, PairU32ConstString>>(
            it,
            MapStringBasicStringU32::end(&raw mut (*this).import_export_function_names),
        ) {
            shl_string(
                out,
                &raw const (*__map_iterator::<TreeIteratorStringBasicStringU32>::arrow(&raw const it)).second,
            );
            maybe_add_comment(out, function_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
        } else {
            shl_u32(shl(out, c"$func".as_ptr()), function_index);
        }
    }
}

pub unsafe fn get(map: *const AdaptiveMap<WireBytesRef>, index: u32) -> WireBytesRef {
    let result = AdaptiveMap::<WireBytesRef>::get(map, index);
    if result.is_null() {
        return WireBytesRef::new();
    }
    *result
}

pub unsafe fn get_indirect_name_map(
    map: *const AdaptiveMap<AdaptiveMap<WireBytesRef>>,
    outer_index: u32,
    inner_index: u32,
) -> WireBytesRef {
    let inner = AdaptiveMap::<AdaptiveMap<WireBytesRef>>::get(map, outer_index);
    if inner.is_null() {
        return WireBytesRef::new();
    }
    get(inner, inner_index)
}

impl NamesProvider {
    pub unsafe fn print_local_name(
        this: *mut Self,
        out: *mut StringBuilder,
        function_index: u32,
        local_index: u32,
        index_as_comment: IndexAsComment,
    ) {
        Self::decode_names_if_not_yet_done(this);
        let ref_ = get_indirect_name_map(
            &raw const (*(*this).name_section_names.arrow()).local_names,
            function_index,
            local_index,
        );
        if ref_.is_set() {
            shl_i8(out, b'$' as i8);
            Self::write_ref(this, out, ref_);
            maybe_add_comment(out, local_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
        } else {
            shl_u32(shl(out, c"$var".as_ptr()), local_index);
        }
    }

    pub unsafe fn print_label_name(
        this: *mut Self,
        out: *mut StringBuilder,
        function_index: u32,
        label_index: u32,
        fallback_index: u32,
    ) {
        Self::decode_names_if_not_yet_done(this);
        let ref_ = get_indirect_name_map(
            &raw const (*(*this).name_section_names.arrow()).label_names,
            function_index,
            label_index,
        );
        if ref_.is_set() {
            shl_i8(out, b'$' as i8);
            Self::write_ref(this, out, ref_);
        } else {
            shl_u32(shl(out, c"$label".as_ptr()), fallback_index);
        }
    }

    pub unsafe fn print_type_name_u32(
        this: *mut Self,
        out: *mut StringBuilder,
        type_index: u32,
        index_as_comment: IndexAsComment,
    ) {
        Self::decode_names_if_not_yet_done(this);
        let ref_ = get(&raw const (*(*this).name_section_names.arrow()).type_names, type_index);
        if ref_.is_set() {
            shl_i8(out, b'$' as i8);
            Self::write_ref(this, out, ref_);
            maybe_add_comment(out, type_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
            return;
        }
        shl_u32(shl(out, c"$type".as_ptr()), type_index);
    }

    pub unsafe fn print_table_name(
        this: *mut Self,
        out: *mut StringBuilder,
        table_index: u32,
        index_as_comment: IndexAsComment,
    ) {
        Self::decode_names_if_not_yet_done(this);
        let ref_ = get(&raw const (*(*this).name_section_names.arrow()).table_names, table_index);
        if ref_.is_set() {
            shl_i8(out, b'$' as i8);
            Self::write_ref(this, out, ref_);
            maybe_add_comment(out, table_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
            return;
        }
        let it = MapStringBasicStringU32::find(&raw mut (*this).import_export_table_names, &raw const table_index);
        if ne::<u32, basic_string<i8>, __tree_node<ValueTypeStringBasicStringU32, PairU32ConstString>>(
            it,
            MapStringBasicStringU32::end(&raw mut (*this).import_export_table_names),
        ) {
            shl_string(
                out,
                &raw const (*__map_iterator::<TreeIteratorStringBasicStringU32>::arrow(&raw const it)).second,
            );
            maybe_add_comment(out, table_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
            return;
        }
        shl_u32(shl(out, c"$table".as_ptr()), table_index);
    }

    pub unsafe fn print_memory_name(
        this: *mut Self,
        out: *mut StringBuilder,
        memory_index: u32,
        index_as_comment: IndexAsComment,
    ) {
        Self::decode_names_if_not_yet_done(this);
        let ref_ = get(&raw const (*(*this).name_section_names.arrow()).memory_names, memory_index);
        if ref_.is_set() {
            shl_i8(out, b'$' as i8);
            Self::write_ref(this, out, ref_);
            maybe_add_comment(out, memory_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
            return;
        }
        let it = MapStringBasicStringU32::find(&raw mut (*this).import_export_memory_names, &raw const memory_index);
        if ne::<u32, basic_string<i8>, __tree_node<ValueTypeStringBasicStringU32, PairU32ConstString>>(
            it,
            MapStringBasicStringU32::end(&raw mut (*this).import_export_memory_names),
        ) {
            shl_string(
                out,
                &raw const (*__map_iterator::<TreeIteratorStringBasicStringU32>::arrow(&raw const it)).second,
            );
            maybe_add_comment(out, memory_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
            return;
        }
        shl_u32(shl(out, c"$memory".as_ptr()), memory_index);
    }

    pub unsafe fn print_global_name(
        this: *mut Self,
        out: *mut StringBuilder,
        global_index: u32,
        index_as_comment: IndexAsComment,
    ) {
        Self::decode_names_if_not_yet_done(this);
        let ref_ = get(&raw const (*(*this).name_section_names.arrow()).global_names, global_index);
        if ref_.is_set() {
            shl_i8(out, b'$' as i8);
            Self::write_ref(this, out, ref_);
            maybe_add_comment(out, global_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
            return;
        }
        let it = MapStringBasicStringU32::find(&raw mut (*this).import_export_global_names, &raw const global_index);
        if ne::<u32, basic_string<i8>, __tree_node<ValueTypeStringBasicStringU32, PairU32ConstString>>(
            it,
            MapStringBasicStringU32::end(&raw mut (*this).import_export_global_names),
        ) {
            shl_string(
                out,
                &raw const (*__map_iterator::<TreeIteratorStringBasicStringU32>::arrow(&raw const it)).second,
            );
            maybe_add_comment(out, global_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
            return;
        }
        shl_u32(shl(out, c"$global".as_ptr()), global_index);
    }

    pub unsafe fn print_element_segment_name(
        this: *mut Self,
        out: *mut StringBuilder,
        element_segment_index: u32,
        index_as_comment: IndexAsComment,
    ) {
        Self::decode_names_if_not_yet_done(this);
        let ref_ = get(&raw const (*(*this).name_section_names.arrow()).element_segment_names, element_segment_index);
        if ref_.is_set() {
            shl_i8(out, b'$' as i8);
            Self::write_ref(this, out, ref_);
            maybe_add_comment(out, element_segment_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
        } else {
            shl_u32(shl(out, c"$elem".as_ptr()), element_segment_index);
        }
    }

    pub unsafe fn print_data_segment_name(
        this: *mut Self,
        out: *mut StringBuilder,
        data_segment_index: u32,
        index_as_comment: IndexAsComment,
    ) {
        Self::decode_names_if_not_yet_done(this);
        let ref_ = get(&raw const (*(*this).name_section_names.arrow()).data_segment_names, data_segment_index);
        if ref_.is_set() {
            shl_i8(out, b'$' as i8);
            Self::write_ref(this, out, ref_);
            maybe_add_comment(out, data_segment_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
        } else {
            shl_u32(shl(out, c"$data".as_ptr()), data_segment_index);
        }
    }

    pub unsafe fn print_field_name(
        this: *mut Self,
        out: *mut StringBuilder,
        struct_index: u32,
        field_index: u32,
        index_as_comment: IndexAsComment,
    ) {
        Self::decode_names_if_not_yet_done(this);
        let ref_ = get_indirect_name_map(
            &raw const (*(*this).name_section_names.arrow()).field_names,
            struct_index,
            field_index,
        );
        if ref_.is_set() {
            shl_i8(out, b'$' as i8);
            Self::write_ref(this, out, ref_);
            maybe_add_comment(out, field_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
            return;
        }
        shl_u32(shl(out, c"$field".as_ptr()), field_index);
    }

    pub unsafe fn print_tag_name(
        this: *mut Self,
        out: *mut StringBuilder,
        tag_index: u32,
        index_as_comment: IndexAsComment,
    ) {
        Self::decode_names_if_not_yet_done(this);
        let ref_ = get(&raw const (*(*this).name_section_names.arrow()).tag_names, tag_index);
        if ref_.is_set() {
            shl_i8(out, b'$' as i8);
            Self::write_ref(this, out, ref_);
            maybe_add_comment(out, tag_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
            return;
        }
        let it = MapStringBasicStringU32::find(&raw mut (*this).import_export_tag_names, &raw const tag_index);
        if ne::<u32, basic_string<i8>, __tree_node<ValueTypeStringBasicStringU32, PairU32ConstString>>(
            it,
            MapStringBasicStringU32::end(&raw mut (*this).import_export_tag_names),
        ) {
            shl_string(
                out,
                &raw const (*__map_iterator::<TreeIteratorStringBasicStringU32>::arrow(&raw const it)).second,
            );
            maybe_add_comment(out, tag_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
            return;
        }
        shl_u32(shl(out, c"$tag".as_ptr()), tag_index);
    }

    pub unsafe fn print_heap_type(this: *mut Self, out: *mut StringBuilder, type_: HeapType) {
        if type_.base.has_index() {
            if type_.base.is_exact() {
                shl(out, c"exact ".as_ptr());
            }
            Self::print_type_name(this, out, type_.ref_index(), IndexAsComment::DontPrintIndex);
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                HeapType::name(t.p(), &raw const type_);
                shl_string(out, t.live());
            }
        }
    }

    pub unsafe fn print_value_type(this: *mut Self, out: *mut StringBuilder, type_: ValueType) {
        if type_.base.has_index() {
            shl(out, if type_.base.is_nullable() { c"(ref null ".as_ptr() } else { c"(ref ".as_ptr() });
            if type_.base.is_exact() {
                shl(out, c"exact ".as_ptr());
            }
            Self::print_type_name(this, out, type_.ref_index(), IndexAsComment::DontPrintIndex);
            shl_i8(out, b')' as i8);
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                ValueTypeBase::name(t.p(), &raw const type_.base);
                shl_string(out, t.live());
            }
        }
    }
}

pub unsafe fn string_map_size(map: *const MapStringBasicStringU32) -> usize {
    let mut result = content_size_map::<u32, basic_string<i8>>(map);
    let mut begin = MapStringBasicStringU32::begin_const(map);
    let end = MapStringBasicStringU32::end_const(map);
    while ne_tree_const_iterator::<u32, basic_string<i8>, __tree_node<ValueTypeStringBasicStringU32, PairU32ConstString>>(
        begin, end,
    ) {
        let entry = __map_const_iterator::<TreeConstIteratorU32ValueTypeString>::deref(&raw const begin);
        result = result.wrapping_add(<basic_string<i8>>::size(&raw const (*entry).second));
        __map_const_iterator::<TreeConstIteratorU32ValueTypeString>::inc(&raw mut begin);
    }
    result
}

impl NamesProvider {
    pub unsafe fn estimate_current_memory_consumption(this: *const Self) -> usize {
        let mut result: usize = size_of::<Self>();
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex));
            if (*this).name_section_names.to_bool() {
                let names = (*this).name_section_names.get();
                result =
                    result.wrapping_add(AdaptiveMap::<AdaptiveMap<WireBytesRef>>::estimate_current_memory_consumption(
                        &raw const (*names).local_names,
                    ));
                result =
                    result.wrapping_add(AdaptiveMap::<AdaptiveMap<WireBytesRef>>::estimate_current_memory_consumption(
                        &raw const (*names).label_names,
                    ));
                result = result.wrapping_add(AdaptiveMap::<WireBytesRef>::estimate_current_memory_consumption(
                    &raw const (*names).type_names,
                ));
                result = result.wrapping_add(AdaptiveMap::<WireBytesRef>::estimate_current_memory_consumption(
                    &raw const (*names).table_names,
                ));
                result = result.wrapping_add(AdaptiveMap::<WireBytesRef>::estimate_current_memory_consumption(
                    &raw const (*names).memory_names,
                ));
                result = result.wrapping_add(AdaptiveMap::<WireBytesRef>::estimate_current_memory_consumption(
                    &raw const (*names).global_names,
                ));
                result = result.wrapping_add(AdaptiveMap::<WireBytesRef>::estimate_current_memory_consumption(
                    &raw const (*names).element_segment_names,
                ));
                result = result.wrapping_add(AdaptiveMap::<WireBytesRef>::estimate_current_memory_consumption(
                    &raw const (*names).data_segment_names,
                ));
                result =
                    result.wrapping_add(AdaptiveMap::<AdaptiveMap<WireBytesRef>>::estimate_current_memory_consumption(
                        &raw const (*names).field_names,
                    ));
                result = result.wrapping_add(AdaptiveMap::<WireBytesRef>::estimate_current_memory_consumption(
                    &raw const (*names).tag_names,
                ));
            }
            result = result.wrapping_add(string_map_size(&raw const (*this).import_export_function_names));
            result = result.wrapping_add(string_map_size(&raw const (*this).import_export_table_names));
            result = result.wrapping_add(string_map_size(&raw const (*this).import_export_memory_names));
            result = result.wrapping_add(string_map_size(&raw const (*this).import_export_global_names));
            result = result.wrapping_add(string_map_size(&raw const (*this).import_export_tag_names));
        }
        if (*V8_FLAGS.p()).trace_wasm_offheap_memory.to_bool() {
            print_f(c"NamesProvider: %zu\n".as_ptr(), rt::va!(result));
        }
        result
    }
}

impl CanonicalTypeNamesProvider {
    pub unsafe fn estimate_current_memory_consumption(this: *const Self) -> usize {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex));
        let mut result: usize = size_of::<*const Self>().wrapping_add((*this).payload_size_estimate);
        result = result.wrapping_add(
            VectorI8UniqueArrayAllocator::capacity(&raw const (*this).type_names)
                .wrapping_mul(size_of::<UniqueArray<i8>>()),
        );
        result =
            result.wrapping_add(content_size_map::<u32, VectorI8UniqueArrayAllocator>(&raw const (*this).field_names));
        let mut begin = MapI8UniqueArrayVector::begin_const(&raw const (*this).field_names);
        let end = MapI8UniqueArrayVector::end_const(&raw const (*this).field_names);
        while ne_tree_const_iterator::<u32, VectorI8UniqueArrayAllocator, TreeNodeI8UniqueArrayVector>(begin, end) {
            let entry = __map_const_iterator::<TreeConstIteratorU32ValueTypeI8>::deref(&raw const begin);
            let vec = &raw const (*entry).second;
            result = result
                .wrapping_add(VectorI8UniqueArrayAllocator::capacity(vec).wrapping_mul(size_of::<UniqueArray<i8>>()));
            __map_const_iterator::<TreeConstIteratorU32ValueTypeI8>::inc(&raw mut begin);
        }
        if (*V8_FLAGS.p()).trace_wasm_offheap_memory.to_bool() {
            print_f(c"CanonicalTypeNamesProvider: %zu\n".as_ptr(), rt::va!(result));
        }
        result
    }

    pub unsafe fn decode_name_sections(this: *mut Self) {
        WasmEngine::decode_all_name_sections(get_wasm_engine(), this);
    }

    pub unsafe fn decode_names(this: *mut Self, native_module: *mut NativeModule) {
        // If the NativeModule is still under construction, skip it for now.
        if !NativeModule::has_wire_bytes(native_module) {
            return;
        }
        let module = NativeModule::module(native_module);
        if AtomicBaseBool::to_bool(&raw const (*(module as *mut WasmModule)).canonical_typenames_decoded.base) {
            return;
        }
        atomic::<bool, AtomicBaseBool>::assign(
            &raw mut (*(module as *mut WasmModule)).canonical_typenames_decoded,
            true,
        );
        let wire_bytes = NativeModule::wire_bytes(native_module);
        let name_section = (*module).name_section;
        if name_section.is_empty() {
            return;
        }
        // The caller of this function holds a lock on the WasmEngine's mutex,
        // so we can rely on the number of known canonical types not changing
        // concurrently.
        VectorI8UniqueArrayAllocator::resize_i8(
            &raw mut (*this).type_names,
            TypeCanonicalizer::get_current_number_of_types(get_type_canonicalizer()),
        );
        let mut added_size: usize = 0;
        decode_canonical_type_names(
            wire_bytes,
            module,
            &raw mut (*this).type_names,
            &raw mut (*this).field_names,
            &raw mut added_size,
        );
        (*this).payload_size_estimate = (*this).payload_size_estimate.wrapping_add(added_size);
    }

    pub unsafe fn print_type_name(
        this: *mut Self,
        out: *mut StringBuilder,
        type_index: CanonicalTypeIndex,
        index_as_comment: IndexAsComment,
    ) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        let index = type_index.base.index;
        if index as usize >= VectorI8UniqueArrayAllocator::size(&raw const (*this).type_names)
            || <UniqueArray<i8>>::empty(VectorI8UniqueArrayAllocator::index(
                &raw mut (*this).type_names,
                index as usize,
            ))
        {
            Self::decode_name_sections(this);
        }
        // {index} should now always be in range, but let's be robust towards
        // invalid parameter values.
        if index as usize >= VectorI8UniqueArrayAllocator::size(&raw const (*this).type_names)
            || <UniqueArray<i8>>::empty(VectorI8UniqueArrayAllocator::index(
                &raw mut (*this).type_names,
                index as usize,
            ))
        {
            shl_u32(shl(out, c"$canon".as_ptr()), index);
            return;
        }
        let name = VectorI8UniqueArrayAllocator::index(&raw mut (*this).type_names, index as usize);
        shl_i8(out, b'$' as i8);
        StringBuilder::write_2(out, <UniqueArray<i8>>::data(name), <UniqueArray<i8>>::size(name));
        maybe_add_comment(out, index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
    }

    pub unsafe fn print_value_type(this: *mut Self, out: *mut StringBuilder, type_: CanonicalValueType) {
        if type_.base.has_index() {
            shl(out, if type_.base.is_nullable() { c"(ref null ".as_ptr() } else { c"(ref ".as_ptr() });
            if type_.base.is_exact() {
                shl(out, c"exact ".as_ptr());
            }
            Self::print_type_name(this, out, type_.ref_index(), IndexAsComment::DontPrintIndex);
            shl_i8(out, b')' as i8);
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                ValueTypeBase::name(t.p(), &raw const type_.base);
                shl_string(out, t.live());
            }
        }
    }

    pub unsafe fn print_field_name(
        this: *mut Self,
        out: *mut StringBuilder,
        struct_index: CanonicalTypeIndex,
        field_index: u32,
    ) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        let index = struct_index.base.index;
        if index as usize >= VectorI8UniqueArrayAllocator::size(&raw const (*this).type_names) {
            Self::decode_name_sections(this);
        }
        let per_type = MapI8UniqueArrayVector::find(&raw mut (*this).field_names, &raw const index);
        if ne::<u32, VectorI8UniqueArrayAllocator, TreeNodeI8UniqueArrayVector>(
            per_type,
            MapI8UniqueArrayVector::end(&raw mut (*this).field_names),
        ) {
            let field_names =
                &raw mut (*__map_iterator::<TreeIteratorI8UniqueArrayVector>::arrow(&raw const per_type)).second;
            if (field_index as usize) < VectorI8UniqueArrayAllocator::size(field_names)
                && !<UniqueArray<i8>>::empty(VectorI8UniqueArrayAllocator::index(field_names, field_index as usize))
            {
                let name =
                    VectorI8UniqueArrayAllocator::index(field_names, field_index as usize) as *const UniqueArray<i8>;
                shl_i8(out, b'$' as i8);
                StringBuilder::write_2(out, <UniqueArray<i8>>::data(name), <UniqueArray<i8>>::size(name));
                return;
            }
        }
        shl_u32(shl(out, c"$field".as_ptr()), field_index);
    }
}
