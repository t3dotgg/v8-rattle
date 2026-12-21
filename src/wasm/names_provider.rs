// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/names-provider.cc, src/wasm/names-provider.h

use crate::lib::atomic::{AtomicBaseFalse, __cxx_atomic_base_impl};
use crate::lib::map::{MapI8, MapStringBasicStringU32, ne, ne_tree_const_iterator};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::lib::vector::{VectorI8UniqueArray, vector};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::Vector;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::strings::unicode_decoder::{DecoderTraitsUtf8Decoder, Utf8Decoder};
use crate::src::utils::utils::printf;
use crate::src::wasm::canonical_types::get_type_canonicalizer;
use crate::src::wasm::module_decoder::{DecodedNameSection, decode_canonical_type_names};
use crate::src::wasm::std_object_sizes::content_size_map;
use crate::src::wasm::string_builder::{StringBuilder, shl, shl_i8, shl_string, shl_u32};
use crate::src::wasm::value_type::{CanonicalTypeIndex, CanonicalValueType, HeapType, ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::{
    EXTERNAL_EXACT_FUNCTION, EXTERNAL_FUNCTION, EXTERNAL_GLOBAL, EXTERNAL_MEMORY, EXTERNAL_TABLE, EXTERNAL_TAG,
};
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_module::{
    IndirectNameMap, ModuleWireBytes, NameMap, WasmExport, WasmImport, WasmModule, WireBytesRef,
};
use crate::third_party::utf8_decoder::utf8_decoder::Utf8DfaDecoder;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamesProvider {
    /// Lazy loading must guard against concurrent modifications from multiple
    /// {WasmModuleObject}s.
    pub mutex: Mutex,
    pub has_decoded: bool,
    pub has_computed_function_import_names: bool,
    pub has_computed_import_names: bool,
    pub module: Ptr<WasmModule>,
    pub wire_bytes: Vector<u8>,
    pub name_section_names: unique_ptr<DecodedNameSection, default_delete<DecodedNameSection>>,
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
        &self,
        out: Ptr<StringBuilder>,
        type_index: ModuleTypeIndex,
        index_as_comment: IndexAsComment,
    ) {
        self.print_type_name_u32(out, type_index.index, index_as_comment);
    }
}

impl rt::Destroy for NamesProvider {
    #[inline(always)]
    unsafe fn destroy(this: *mut NamesProvider) { NamesProvider::destroy(&*this) }
}

/// Specialized version for canonical type names.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalTypeNamesProvider {
    pub type_names: VectorI8UniqueArray,
    pub field_names: MapI8,
    pub mutex: Mutex,
    pub payload_size_estimate: usize,
}

impl CanonicalTypeNamesProvider {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.mutex.destroy();
        self.field_names.destroy();
        self.type_names.destroy_2();
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().type_names = VectorI8UniqueArray::new();
        self.field_names.construct();
        self.mutex.construct();
        self.m().payload_size_estimate = 0;
    }
}

impl NamesProvider {
    pub unsafe fn construct(&self, module: Ptr<WasmModule>, wire_bytes: Vector<u8>) {
        self.mutex.construct();
        self.m().has_decoded = false;
        self.m().has_computed_function_import_names = false;
        self.m().has_computed_import_names = false;
        self.m().module = module;
        self.m().wire_bytes = wire_bytes;
        self.m().name_section_names = unique_ptr::<DecodedNameSection, default_delete<DecodedNameSection>>::new();
        self.import_export_function_names.construct();
        self.import_export_table_names.construct();
        self.import_export_memory_names.construct();
        self.import_export_global_names.construct();
        self.import_export_tag_names.construct();
    }

    pub unsafe fn destroy(&self) {
        self.import_export_tag_names.destroy();
        self.import_export_global_names.destroy();
        self.import_export_memory_names.destroy();
        self.import_export_table_names.destroy();
        self.import_export_function_names.destroy();
        self.name_section_names.destroy::<(), (), (), ()>();
        self.mutex.destroy();
    }

    pub unsafe fn decode_names_if_not_yet_done(&self) {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.has_decoded {
            return;
        }
        self.m().has_decoded = true;
        self.name_section_names.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<DecodedNameSection>()).cast::<DecodedNameSection>();
            p.construct(self.wire_bytes, self.module.name_section);
            p
        });
        self.compute_names_from_imports_exports();
    }

    /// Function names are generally handled separately from other names; in
    /// particular we support decoding function names without decoding any other
    /// names, in which case also computing fallback names from imports and exports
    /// must happen separately.
    pub unsafe fn compute_function_names_from_imports_exports(&self) {
        rt::dcheck!(!self.has_computed_function_import_names);
        self.m().has_computed_function_import_names = true;
        // When tracing streaming compilations, we might not yet have wire bytes.
        if self.wire_bytes.empty() {
            return;
        }
        for import in rt::each(self.module.import_table.begin().__i, self.module.import_table.end().__i) {
            if import.kind != EXTERNAL_FUNCTION && import.kind != EXTERNAL_EXACT_FUNCTION {
                continue;
            }
            if self.module.lazily_generated_names.has(import.index) {
                continue;
            }
            self.compute_import_name(import, self.import_export_function_names.p());
        }
        for ex in rt::each(self.module.export_table.begin().__i, self.module.export_table.end().__i) {
            if ex.kind != EXTERNAL_FUNCTION {
                continue;
            }
            if self.module.lazily_generated_names.has(ex.index) {
                continue;
            }
            self.compute_export_name(ex, self.import_export_function_names.p());
        }
    }

    pub unsafe fn compute_names_from_imports_exports(&self) {
        rt::dcheck!(!self.has_computed_import_names);
        self.m().has_computed_import_names = true;
        // When tracing streaming compilations, we might not yet have wire bytes.
        if self.wire_bytes.empty() {
            return;
        }
        rt::dcheck!(self.has_decoded);
        for import in rt::values(self.module.import_table.begin().__i, self.module.import_table.end().__i) {
            match import.kind {
                EXTERNAL_FUNCTION | EXTERNAL_EXACT_FUNCTION => {
                    // Functions are handled separately.
                }
                EXTERNAL_TABLE => {
                    if self.name_section_names.table_names.has(import.index) {
                        continue;
                    }
                    self.compute_import_name(import.p(), self.import_export_table_names.p());
                }
                EXTERNAL_MEMORY => {
                    if self.name_section_names.memory_names.has(import.index) {
                        continue;
                    }
                    self.compute_import_name(import.p(), self.import_export_memory_names.p());
                }
                EXTERNAL_GLOBAL => {
                    if self.name_section_names.global_names.has(import.index) {
                        continue;
                    }
                    self.compute_import_name(import.p(), self.import_export_global_names.p());
                }
                EXTERNAL_TAG => {
                    if self.name_section_names.tag_names.has(import.index) {
                        continue;
                    }
                    self.compute_import_name(import.p(), self.import_export_tag_names.p());
                }
                _ => {}
            }
        }
        for ex in rt::each(self.module.export_table.begin().__i, self.module.export_table.end().__i) {
            match ex.kind {
                EXTERNAL_FUNCTION | EXTERNAL_EXACT_FUNCTION => {
                    // Functions are handled separately.
                }
                EXTERNAL_TABLE => {
                    if self.name_section_names.table_names.has(ex.index) {
                        continue;
                    }
                    self.compute_export_name(ex, self.import_export_table_names.p());
                }
                EXTERNAL_MEMORY => {
                    if self.name_section_names.memory_names.has(ex.index) {
                        continue;
                    }
                    self.compute_export_name(ex, self.import_export_memory_names.p());
                }
                EXTERNAL_GLOBAL => {
                    if self.name_section_names.global_names.has(ex.index) {
                        continue;
                    }
                    self.compute_export_name(ex, self.import_export_global_names.p());
                }
                EXTERNAL_TAG => {
                    if self.name_section_names.tag_names.has(ex.index) {
                        continue;
                    }
                    self.compute_export_name(ex, self.import_export_tag_names.p());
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
pub unsafe fn sanitize_unicode_name(out: Ptr<StringBuilder>, utf8_src: Ptr<u8>, length: usize) {
    if length == 0 {
        // Illegal nullptrs arise below when length == 0.
        return;
    }
    let utf8_data = Vector::with_data(utf8_src, length);
    rt::local!(decoder = Utf8Decoder::construct(utf8_data));
    rt::scoped!(vector<u16, allocator<u16>>, utf16 = vector::<u16, allocator<u16>>::with_n(decoder.utf16_length() as usize));
    decoder.decode_u16::<{ Utf8DfaDecoder::ACCEPT }, Utf8DfaDecoder, { DecoderTraitsUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES }>(utf16.data_mut(), utf8_data);
    for c in rt::values(utf16.begin_mut().__i, utf16.end_mut().__i) {
        if c < 32 || c >= 127 {
            shl_i8(out, b'_' as i8);
        } else {
            shl_i8(out, *IDENTIFIER_CHAR.p().cast::<i8>().offset((c as i32 - 32) as isize));
        }
    }
}

impl NamesProvider {
    pub unsafe fn compute_import_name(&self, import: Ptr<WasmImport>, target: Ptr<MapStringBasicStringU32>) {
        let mod_start = self.wire_bytes.begin().offset(import.module_name.offset() as isize);
        let mod_length = import.module_name.length() as usize;
        let field_start = self.wire_bytes.begin().offset(import.field_name.offset() as isize);
        let field_length = import.field_name.length() as usize;
        rt::object!(buffer = StringBuilder::construct());
        shl_i8(buffer, b'$' as i8);
        sanitize_unicode_name(buffer, mod_start, mod_length);
        shl_i8(buffer, b'.' as i8);
        sanitize_unicode_name(buffer, field_start, field_length);
        rt::scoped!(string, t = string::with_value_and_n(buffer.start(), buffer.length(), rt::zeroed!(allocator<i8>)));
        target.index_copy(import.index.p()).assign_move(t.p());
    }

    pub unsafe fn compute_export_name(&self, ex: Ptr<WasmExport>, target: Ptr<MapStringBasicStringU32>) {
        if ne(target.find_mut(ex.index.p()), target.end_mut()) {
            return;
        }
        let length = ex.name.length() as usize;
        if length == 0 {
            return;
        }
        rt::object!(buffer = StringBuilder::construct());
        shl_i8(buffer, b'$' as i8);
        sanitize_unicode_name(buffer, self.wire_bytes.begin().offset(ex.name.offset() as isize), length);
        rt::scoped!(string, t = string::with_value_and_n(buffer.start(), buffer.length(), rt::zeroed!(allocator<i8>)));
        target.index_copy(ex.index.p()).assign_move(t.p());
    }
}

#[inline(always)]
pub unsafe fn maybe_add_comment(out: Ptr<StringBuilder>, index: u32, add_comment: bool) {
    if add_comment {
        shl(shl_u32(shl(out, c" (;".p()), index), c";)".p());
    }
}

impl NamesProvider {
    pub unsafe fn write_ref(&self, out: Ptr<StringBuilder>, ref_: WireBytesRef) {
        out.write(self.wire_bytes.begin().offset(ref_.offset() as isize), ref_.length() as usize);
    }

    pub unsafe fn print_function_name(
        &self,
        out: Ptr<StringBuilder>,
        function_index: u32,
        behavior: FunctionNamesBehavior,
        index_as_comment: IndexAsComment,
    ) {
        // Function names are stored elsewhere, because we need to access them
        // during (streaming) compilation when the NamesProvider isn't ready yet.
        let ref_ = self
            .module
            .lazily_generated_names
            .lookup_function_name(ModuleWireBytes::new(self.wire_bytes), function_index);
        if ref_.is_set() {
            if matches!(behavior, FunctionNamesBehavior::DevTools) {
                shl_i8(out, b'$' as i8);
                self.write_ref(out, ref_);
                maybe_add_comment(out, function_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
            } else {
                // For WasmInternal behavior, function names don't get a `$` prefix.
                self.write_ref(out, ref_);
            }
            return;
        }
        if matches!(behavior, FunctionNamesBehavior::WasmInternal) {
            return;
        }
        {
            let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
            if !self.has_computed_function_import_names {
                self.compute_function_names_from_imports_exports();
            }
        }
        let it = self.import_export_function_names.find_mut(function_index.p());
        if ne(it, self.import_export_function_names.end_mut()) {
            shl_string(out, it.arrow().second.p());
            maybe_add_comment(out, function_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
        } else {
            shl_u32(shl(out, c"$func".p()), function_index);
        }
    }
}

pub unsafe fn get(map: Ptr<NameMap>, index: u32) -> WireBytesRef {
    let result = map.get(index);
    if result.is_null() {
        return WireBytesRef::new();
    }
    *result
}

pub unsafe fn get_indirect_name_map(map: Ptr<IndirectNameMap>, outer_index: u32, inner_index: u32) -> WireBytesRef {
    let inner = map.get(outer_index);
    if inner.is_null() {
        return WireBytesRef::new();
    }
    get(inner, inner_index)
}

impl NamesProvider {
    pub unsafe fn print_local_name(
        &self,
        out: Ptr<StringBuilder>,
        function_index: u32,
        local_index: u32,
        index_as_comment: IndexAsComment,
    ) {
        self.decode_names_if_not_yet_done();
        let ref_ = get_indirect_name_map(self.name_section_names.local_names.p(), function_index, local_index);
        if ref_.is_set() {
            shl_i8(out, b'$' as i8);
            self.write_ref(out, ref_);
            maybe_add_comment(out, local_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
        } else {
            shl_u32(shl(out, c"$var".p()), local_index);
        }
    }

    pub unsafe fn print_label_name(
        &self,
        out: Ptr<StringBuilder>,
        function_index: u32,
        label_index: u32,
        fallback_index: u32,
    ) {
        self.decode_names_if_not_yet_done();
        let ref_ = get_indirect_name_map(self.name_section_names.label_names.p(), function_index, label_index);
        if ref_.is_set() {
            shl_i8(out, b'$' as i8);
            self.write_ref(out, ref_);
        } else {
            shl_u32(shl(out, c"$label".p()), fallback_index);
        }
    }

    pub unsafe fn print_type_name_u32(
        &self,
        out: Ptr<StringBuilder>,
        type_index: u32,
        index_as_comment: IndexAsComment,
    ) {
        self.decode_names_if_not_yet_done();
        let ref_ = get(self.name_section_names.type_names.p(), type_index);
        if ref_.is_set() {
            shl_i8(out, b'$' as i8);
            self.write_ref(out, ref_);
            maybe_add_comment(out, type_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
            return;
        }
        shl_u32(shl(out, c"$type".p()), type_index);
    }

    pub unsafe fn print_table_name(&self, out: Ptr<StringBuilder>, table_index: u32, index_as_comment: IndexAsComment) {
        self.decode_names_if_not_yet_done();
        let ref_ = get(self.name_section_names.table_names.p(), table_index);
        if ref_.is_set() {
            shl_i8(out, b'$' as i8);
            self.write_ref(out, ref_);
            maybe_add_comment(out, table_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
            return;
        }
        let it = self.import_export_table_names.find_mut(table_index.p());
        if ne(it, self.import_export_table_names.end_mut()) {
            shl_string(out, it.arrow().second.p());
            maybe_add_comment(out, table_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
            return;
        }
        shl_u32(shl(out, c"$table".p()), table_index);
    }

    pub unsafe fn print_memory_name(
        &self,
        out: Ptr<StringBuilder>,
        memory_index: u32,
        index_as_comment: IndexAsComment,
    ) {
        self.decode_names_if_not_yet_done();
        let ref_ = get(self.name_section_names.memory_names.p(), memory_index);
        if ref_.is_set() {
            shl_i8(out, b'$' as i8);
            self.write_ref(out, ref_);
            maybe_add_comment(out, memory_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
            return;
        }
        let it = self.import_export_memory_names.find_mut(memory_index.p());
        if ne(it, self.import_export_memory_names.end_mut()) {
            shl_string(out, it.arrow().second.p());
            maybe_add_comment(out, memory_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
            return;
        }
        shl_u32(shl(out, c"$memory".p()), memory_index);
    }

    pub unsafe fn print_global_name(
        &self,
        out: Ptr<StringBuilder>,
        global_index: u32,
        index_as_comment: IndexAsComment,
    ) {
        self.decode_names_if_not_yet_done();
        let ref_ = get(self.name_section_names.global_names.p(), global_index);
        if ref_.is_set() {
            shl_i8(out, b'$' as i8);
            self.write_ref(out, ref_);
            maybe_add_comment(out, global_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
            return;
        }
        let it = self.import_export_global_names.find_mut(global_index.p());
        if ne(it, self.import_export_global_names.end_mut()) {
            shl_string(out, it.arrow().second.p());
            maybe_add_comment(out, global_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
            return;
        }
        shl_u32(shl(out, c"$global".p()), global_index);
    }

    pub unsafe fn print_element_segment_name(
        &self,
        out: Ptr<StringBuilder>,
        element_segment_index: u32,
        index_as_comment: IndexAsComment,
    ) {
        self.decode_names_if_not_yet_done();
        let ref_ = get(self.name_section_names.element_segment_names.p(), element_segment_index);
        if ref_.is_set() {
            shl_i8(out, b'$' as i8);
            self.write_ref(out, ref_);
            maybe_add_comment(out, element_segment_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
        } else {
            shl_u32(shl(out, c"$elem".p()), element_segment_index);
        }
    }

    pub unsafe fn print_data_segment_name(
        &self,
        out: Ptr<StringBuilder>,
        data_segment_index: u32,
        index_as_comment: IndexAsComment,
    ) {
        self.decode_names_if_not_yet_done();
        let ref_ = get(self.name_section_names.data_segment_names.p(), data_segment_index);
        if ref_.is_set() {
            shl_i8(out, b'$' as i8);
            self.write_ref(out, ref_);
            maybe_add_comment(out, data_segment_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
        } else {
            shl_u32(shl(out, c"$data".p()), data_segment_index);
        }
    }

    pub unsafe fn print_field_name(
        &self,
        out: Ptr<StringBuilder>,
        struct_index: u32,
        field_index: u32,
        index_as_comment: IndexAsComment,
    ) {
        self.decode_names_if_not_yet_done();
        let ref_ = get_indirect_name_map(self.name_section_names.field_names.p(), struct_index, field_index);
        if ref_.is_set() {
            shl_i8(out, b'$' as i8);
            self.write_ref(out, ref_);
            maybe_add_comment(out, field_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
            return;
        }
        shl_u32(shl(out, c"$field".p()), field_index);
    }

    pub unsafe fn print_tag_name(&self, out: Ptr<StringBuilder>, tag_index: u32, index_as_comment: IndexAsComment) {
        self.decode_names_if_not_yet_done();
        let ref_ = get(self.name_section_names.tag_names.p(), tag_index);
        if ref_.is_set() {
            shl_i8(out, b'$' as i8);
            self.write_ref(out, ref_);
            maybe_add_comment(out, tag_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
            return;
        }
        let it = self.import_export_tag_names.find_mut(tag_index.p());
        if ne(it, self.import_export_tag_names.end_mut()) {
            shl_string(out, it.arrow().second.p());
            maybe_add_comment(out, tag_index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
            return;
        }
        shl_u32(shl(out, c"$tag".p()), tag_index);
    }

    pub unsafe fn print_heap_type(&self, out: Ptr<StringBuilder>, type_: HeapType) {
        if type_.has_index() {
            if type_.is_exact() {
                shl(out, c"exact ".p());
            }
            self.print_type_name(out, type_.ref_index(), IndexAsComment::DontPrintIndex);
        } else {
            rt::object!(string, t = type_.name());
            shl_string(out, t);
        }
    }

    pub unsafe fn print_value_type(&self, out: Ptr<StringBuilder>, type_: ValueType) {
        if type_.has_index() {
            shl(out, if type_.is_nullable() { c"(ref null ".p() } else { c"(ref ".p() });
            if type_.is_exact() {
                shl(out, c"exact ".p());
            }
            self.print_type_name(out, type_.ref_index(), IndexAsComment::DontPrintIndex);
            shl_i8(out, b')' as i8);
        } else {
            rt::object!(string, t = type_.name());
            shl_string(out, t);
        }
    }
}

pub unsafe fn string_map_size(map: Ptr<MapStringBasicStringU32>) -> usize {
    let mut result = content_size_map(map);
    let begin = map.begin();
    let end = map.end();
    while ne_tree_const_iterator(begin, end) {
        let entry = begin.deref();
        result = result.wrapping_add(entry.second.size());
        begin.inc();
    }
    result
}

impl NamesProvider {
    pub unsafe fn estimate_current_memory_consumption(&self) -> usize {
        let mut result: usize = size_of::<Self>();
        {
            let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
            if self.name_section_names.to_bool() {
                let names = self.name_section_names.get();
                result = result.wrapping_add(names.local_names.estimate_current_memory_consumption());
                result = result.wrapping_add(names.label_names.estimate_current_memory_consumption());
                result = result.wrapping_add(names.type_names.estimate_current_memory_consumption());
                result = result.wrapping_add(names.table_names.estimate_current_memory_consumption());
                result = result.wrapping_add(names.memory_names.estimate_current_memory_consumption());
                result = result.wrapping_add(names.global_names.estimate_current_memory_consumption());
                result = result.wrapping_add(names.element_segment_names.estimate_current_memory_consumption());
                result = result.wrapping_add(names.data_segment_names.estimate_current_memory_consumption());
                result = result.wrapping_add(names.field_names.estimate_current_memory_consumption());
                result = result.wrapping_add(names.tag_names.estimate_current_memory_consumption());
            }
            result = result.wrapping_add(string_map_size(self.import_export_function_names.p()));
            result = result.wrapping_add(string_map_size(self.import_export_table_names.p()));
            result = result.wrapping_add(string_map_size(self.import_export_memory_names.p()));
            result = result.wrapping_add(string_map_size(self.import_export_global_names.p()));
            result = result.wrapping_add(string_map_size(self.import_export_tag_names.p()));
        }
        if V8_FLAGS.trace_wasm_offheap_memory.to_value() {
            printf(c"NamesProvider: %zu\n".p(), rt::va!(result));
        }
        result
    }
}

impl CanonicalTypeNamesProvider {
    pub unsafe fn estimate_current_memory_consumption(&self) -> usize {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        let mut result: usize = size_of::<Ptr<Self>>().wrapping_add(self.payload_size_estimate);
        result = result.wrapping_add(self.type_names.capacity().wrapping_mul(size_of::<UniqueArray<i8>>()));
        result = result.wrapping_add(content_size_map(self.field_names.p()));
        let begin = self.field_names.begin();
        let end = self.field_names.end();
        while ne_tree_const_iterator(begin, end) {
            let entry = begin.deref();
            let vec = entry.second.p();
            result = result.wrapping_add(vec.capacity().wrapping_mul(size_of::<UniqueArray<i8>>()));
            begin.inc();
        }
        if V8_FLAGS.trace_wasm_offheap_memory.to_value() {
            printf(c"CanonicalTypeNamesProvider: %zu\n".p(), rt::va!(result));
        }
        result
    }

    pub unsafe fn decode_name_sections(&self) { get_wasm_engine().decode_all_name_sections(self.p()); }

    pub unsafe fn decode_names(&self, native_module: Ptr<NativeModule>) {
        // If the NativeModule is still under construction, skip it for now.
        if !native_module.has_wire_bytes() {
            return;
        }
        let module = native_module.module();
        if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&module.canonical_typenames_decoded) {
            return;
        }
        module.canonical_typenames_decoded.assign(true);
        let wire_bytes = native_module.wire_bytes();
        let name_section = module.name_section;
        if name_section.is_empty() {
            return;
        }
        // The caller of this function holds a lock on the WasmEngine's mutex,
        // so we can rely on the number of known canonical types not changing
        // concurrently.
        self.type_names.resize_usize_2(get_type_canonicalizer().get_current_number_of_types());
        let mut added_size: usize = 0;
        decode_canonical_type_names(wire_bytes, module, self.type_names.p(), self.field_names.p(), added_size.p());
        self.m().payload_size_estimate = self.payload_size_estimate.wrapping_add(added_size);
    }

    pub unsafe fn print_type_name(
        &self,
        out: Ptr<StringBuilder>,
        type_index: CanonicalTypeIndex,
        index_as_comment: IndexAsComment,
    ) {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        let index = type_index.index;
        if index as usize >= self.type_names.size() || self.type_names.index_mut(index as usize).empty() {
            self.decode_name_sections();
        }
        // {index} should now always be in range, but let's be robust towards
        // invalid parameter values.
        if index as usize >= self.type_names.size() || self.type_names.index_mut(index as usize).empty() {
            shl_u32(shl(out, c"$canon".p()), index);
            return;
        }
        let name = self.type_names.index_mut(index as usize);
        shl_i8(out, b'$' as i8);
        out.write_2(name.data(), name.size());
        maybe_add_comment(out, index, !matches!(index_as_comment, IndexAsComment::DontPrintIndex));
    }

    pub unsafe fn print_value_type(&self, out: Ptr<StringBuilder>, type_: CanonicalValueType) {
        if type_.has_index() {
            shl(out, if type_.is_nullable() { c"(ref null ".p() } else { c"(ref ".p() });
            if type_.is_exact() {
                shl(out, c"exact ".p());
            }
            self.print_type_name(out, type_.ref_index(), IndexAsComment::DontPrintIndex);
            shl_i8(out, b')' as i8);
        } else {
            rt::object!(string, t = type_.name());
            shl_string(out, t);
        }
    }

    pub unsafe fn print_field_name(&self, out: Ptr<StringBuilder>, struct_index: CanonicalTypeIndex, field_index: u32) {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        let index = struct_index.index;
        if index as usize >= self.type_names.size() {
            self.decode_name_sections();
        }
        let per_type = self.field_names.find_mut(index.p());
        if ne(per_type, self.field_names.end_mut()) {
            let field_names = per_type.arrow().second.p();
            if (field_index as usize) < field_names.size() && !field_names.index_mut(field_index as usize).empty() {
                let name = field_names.index_mut(field_index as usize);
                shl_i8(out, b'$' as i8);
                out.write_2(name.data(), name.size());
                return;
            }
        }
        shl_u32(shl(out, c"$field".p()), field_index);
    }
}
