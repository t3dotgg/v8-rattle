// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/embedded-file-writer.cc, src/snapshot/embedded/embedded-file-writer.h

use std::ptr;
use crate::imports::{exit, strcmp, strncmp};
use crate::lib::array::array;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::map::{MapI32String, ne};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::optional_3;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::utility::make_pair;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::base::logging::{check_eq_3, check_ge, v8_fatal};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::wrappers::fclose;
use crate::src::base::strings::snprintf;
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins::{Builtin, Builtins, inc};
use crate::src::codegen::code_comments::CodeCommentsIterator;
use crate::src::codegen::source_position_table::{FunctionEntryFilter, IterationFilter, SourcePositionTableIterator};
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::flags::flags::FlagValues;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::embedded::embedded_file_writer_interface::{
    DEFAULT_EMBEDDED_VARIANT, EmbeddedFileWriterInterface, LabelInfo,
};
use crate::src::snapshot::embedded::platform_embedded_file_writer_base::{
    DataDirective, PlatformEmbeddedFileWriterBase, data_directive_size, new_platform_embedded_file_writer,
    pointer_size_directive,
};
use crate::src::utils::utils::printf;
use rt::{Place as _, Ptr, Text as _};

/// Generates the embedded.S file which is later compiled into the final v8
/// binary. Its contents are exported through two symbols:
///
/// v8<variant>_embedded_blob_ (intptr_t):
///     a pointer to the start of the embedded blob.
/// v8<variant>_embedded_blob_size_ (uint32_t):
///     size of the embedded blob in bytes.
///
/// The variant is usually "Default" but can be modified in multisnapshot builds.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbeddedFileWriter {
    pub base: EmbeddedFileWriterInterface,
    pub source_positions: [vector<u8, allocator<u8>>; crate::builtin_definitions::COUNT as usize],
    pub code_comments: [vector<u8, allocator<u8>>; crate::builtin_definitions::COUNT as usize],
    pub label_info: [vector<LabelInfo, allocator<LabelInfo>>; crate::builtin_definitions::COUNT as usize],
    pub external_filenames: MapI32String,
    pub external_filenames_by_index: vector<Ptr<i8>, allocator<Ptr<i8>>>,
    /// Filename to use when source locations are missing.
    pub builtin_marker_sources_id: i32,
    /// The file to generate or nullptr.
    pub embedded_src_path: Ptr<i8>,
    /// The variant is only used in multi-snapshot builds and otherwise set to
    /// "Default".
    pub embedded_variant: Ptr<i8>,
    /// {target_arch} and {target_os} control the generated assembly format. Note
    /// these may differ from both host- and target-platforms specified through
    /// e.g. V8_OS_* and V8_TARGET_ARCH_* defines.
    pub target_arch: Ptr<i8>,
    pub target_os: Ptr<i8>,
}

rt::derives!(EmbeddedFileWriter, base: EmbeddedFileWriterInterface);

impl EmbeddedFileWriter {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<EmbeddedFileWriterInterface>().m() = EmbeddedFileWriterInterface::new();
        self.m().vptr = Ptr::new(rt::table!(EMBEDDED_FILE_WRITER_VTABLE));
        rt::construct_array(
            self.source_positions.p().cast::<vector<u8, allocator<u8>>>(),
            rt::len(self.source_positions.p()),
            |e_1| *e_1.m() = vector::<u8, allocator<u8>>::new(),
        );
        rt::construct_array(
            self.code_comments.p().cast::<vector<u8, allocator<u8>>>(),
            rt::len(self.code_comments.p()),
            |e_2| *e_2.m() = vector::<u8, allocator<u8>>::new(),
        );
        rt::construct_array(
            self.label_info.p().cast::<vector<LabelInfo, allocator<LabelInfo>>>(),
            rt::len(self.label_info.p()),
            |e_3| *e_3.m() = vector::<LabelInfo, allocator<LabelInfo>>::new(),
        );
        self.external_filenames.construct();
        self.m().external_filenames_by_index = vector::<Ptr<i8>, allocator<Ptr<i8>>>::new();
        self.m().builtin_marker_sources_id = 0;
        self.m().embedded_src_path = Ptr::null();
        self.m().embedded_variant = DEFAULT_EMBEDDED_VARIANT.p().cast();
        self.m().target_arch = Ptr::null();
        self.m().target_os = Ptr::null();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(EMBEDDED_FILE_WRITER_VTABLE));
        self.external_filenames_by_index.destroy();
        self.external_filenames.destroy();
        rt::destroy_array(
            self.label_info.p().cast::<vector<LabelInfo, allocator<LabelInfo>>>(),
            rt::len(self.label_info.p()),
        );
        rt::destroy_array(self.code_comments.p().cast::<vector<u8, allocator<u8>>>(), rt::len(self.code_comments.p()));
        rt::destroy_array(
            self.source_positions.p().cast::<vector<u8, allocator<u8>>>(),
            rt::len(self.source_positions.p()),
        );
    }

    #[inline]
    pub unsafe fn set_embedded_file(&self, embedded_src_path: Ptr<i8>) {
        self.m().embedded_src_path = embedded_src_path;
    }

    #[inline]
    pub unsafe fn set_embedded_variant(&self, embedded_variant: Ptr<i8>) {
        if embedded_variant.is_null() {
            return;
        }
        self.m().embedded_variant = embedded_variant;
    }

    #[inline]
    pub unsafe fn set_target_arch(&self, target_arch: Ptr<i8>) { self.m().target_arch = target_arch; }

    #[inline]
    pub unsafe fn set_target_os(&self, target_os: Ptr<i8>) { self.m().target_os = target_os; }

    #[inline]
    pub unsafe fn write_embedded(&self, blob: Ptr<EmbeddedData>) { self.maybe_write_embedded_file(blob); }

    #[inline]
    pub unsafe fn maybe_write_embedded_file(&self, blob: Ptr<EmbeddedData>) {
        if self.embedded_src_path.is_null() {
            return;
        }
        let fp = Self::get_file_descriptor_or_die(self.embedded_src_path);
        rt::scoped!(unique_ptr<PlatformEmbeddedFileWriterBase, default_delete<PlatformEmbeddedFileWriterBase>>, writer = new_platform_embedded_file_writer(self.target_arch, self.target_os));
        writer.set_file(fp);
        self.write_file_prologue(writer.get());
        self.write_external_filenames(writer.get());
        self.write_data_section(writer.get(), blob);
        self.write_code_section(writer.get(), blob);
        self.write_debug_section(writer.get(), blob);
        self.write_file_epilogue(writer.get(), blob);
        fclose(fp);
    }

    #[inline]
    pub unsafe fn get_file_descriptor_or_die(filename: Ptr<i8>) -> Ptr<IOFILE> {
        let fp = OS::f_open(filename, c"w".p());
        if fp.is_null() {
            printf(c"Unable to open file \"%s\" for writing.\n".p(), rt::va!(filename));
            exit(1);
        }
        fp
    }

    #[inline]
    pub unsafe fn write_file_prologue(&self, w: Ptr<PlatformEmbeddedFileWriterBase>) {
        w.comment(c"Autogenerated file. Do not edit.".p());
        w.newline();
        w.file_prologue();
    }

    #[inline]
    pub unsafe fn write_external_filenames(&self, w: Ptr<PlatformEmbeddedFileWriterBase>) {
        // Release builds must not contain debug infos.
        check_eq_3!(self.external_filenames_by_index.size(), 0, c"external_filenames_by_index_.size() == 0");
        w.comment(c"Source positions in the embedded blob refer to filenames by id.".p());
        w.comment(c"Assembly directives here map the id to a filename.".p());
        w.newline();
        // Write external filenames.
        let size = self.external_filenames_by_index.size() as i32;
        for i in 0..size {
            w.declare_external_filename(
                Self::external_filename_index_to_id(i),
                *self.external_filenames_by_index.index(i as usize),
            );
        }
    }

    #[inline]
    pub unsafe fn embedded_blob_code_symbol(&self, ret: Ptr<string>) {
        rt::local!(embedded_blob_code_symbol, array<i8, 256>);
        snprintf(
            span::from_array_mut(embedded_blob_code_symbol),
            c"v8_%s_embedded_blob_code_".p(),
            rt::va!(self.embedded_variant),
        );
        *ret.m() = string::with_value(embedded_blob_code_symbol.data_mut(), rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn embedded_blob_data_symbol(&self, ret: Ptr<string>) {
        rt::local!(embedded_blob_data_symbol, array<i8, 256>);
        snprintf(
            span::from_array_mut(embedded_blob_data_symbol),
            c"v8_%s_embedded_blob_data_".p(),
            rt::va!(self.embedded_variant),
        );
        *ret.m() = string::with_value(embedded_blob_data_symbol.data_mut(), rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn write_data_section(&self, w: Ptr<PlatformEmbeddedFileWriterBase>, blob: Ptr<EmbeddedData>) {
        w.comment(c"The embedded blob data section starts here.".p());
        w.section_ro_data();
        w.align_to_data_alignment();
        {
            rt::object!(string, t = self.embedded_blob_data_symbol());
            w.declare_symbol_global(t.c_str());
        }
        {
            rt::object!(string, t = self.embedded_blob_data_symbol());
            w.dyn_declare_label_prolog(t.c_str());
        }
        {
            rt::object!(string, t = self.embedded_blob_data_symbol());
            w.declare_label(t.c_str());
        }
        Self::write_binary_contents_as_inline_assembly(w, blob.data(), blob.data_size());
        w.dyn_declare_label_epilogue();
        w.newline();
    }

    /// In assembly directives, filename ids need to begin with 1.
    pub const FIRST_EXTERNAL_FILENAME_ID: i32 = 1;

    #[inline]
    pub unsafe fn external_filename_index_to_id(index: i32) -> i32 {
        Self::FIRST_EXTERNAL_FILENAME_ID.wrapping_add(index)
    }

    #[inline]
    pub unsafe fn external_filename_id_to_index(id: i32) -> i32 { id.wrapping_sub(Self::FIRST_EXTERNAL_FILENAME_ID) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbeddedFileWriterVtable {
    pub lookup_or_add_externally_compiled_filename: unsafe fn(*mut EmbeddedFileWriter, *const i8) -> i32,
    pub get_externally_compiled_filename: unsafe fn(*const EmbeddedFileWriter, i32) -> *const i8,
    pub get_externally_compiled_filename_count: unsafe fn(*const EmbeddedFileWriter) -> i32,
    pub prepare_builtin_source_position_map: unsafe fn(*mut EmbeddedFileWriter, *mut Builtins),
}

impl rt::Destroy for EmbeddedFileWriter {
    #[inline(always)]
    unsafe fn destroy(this: *mut EmbeddedFileWriter) { EmbeddedFileWriter::destroy(&*this) }
}

pub static EMBEDDED_FILE_WRITER_VTABLE: rt::Const<(rt::VTable<EmbeddedFileWriterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EmbeddedFileWriterVtable {
            lookup_or_add_externally_compiled_filename: |p0, p1| unsafe {
                (*p0).lookup_or_add_externally_compiled_filename(Ptr::new(p1))
            },
            get_externally_compiled_filename: |p0, p1| unsafe {
                (*p0).get_externally_compiled_filename(p1).raw() as *const i8
            },
            get_externally_compiled_filename_count: |p0| unsafe { (*p0).get_externally_compiled_filename_count() },
            prepare_builtin_source_position_map: |p0, p1| unsafe {
                (*p0).prepare_builtin_source_position_map(Ptr::new(p1))
            },
        },
    },));

pub unsafe fn write_directive_or_separator(
    w: Ptr<PlatformEmbeddedFileWriterBase>,
    current_line_length: i32,
    directive: DataDirective,
) -> i32 {
    let printed_chars: i32 = if current_line_length == 0 {
        w.indented_data_directive(directive)
    } else {
        rt::fprintf(w.fp(), c",".p(), rt::va!())
    };
    current_line_length.wrapping_add(printed_chars)
}

pub unsafe fn write_line_end_if_needed(
    w: Ptr<PlatformEmbeddedFileWriterBase>,
    current_line_length: i32,
    write_size: i32,
) -> i32 {
    // Check if adding ',0xFF...FF\n"' would force a line wrap. This doesn't use
    // the actual size of the string to be written to determine this so it's
    // more conservative than strictly needed.
    if (current_line_length as usize).wrapping_add(3).wrapping_add(write_size.wrapping_mul(2) as usize)
        > TEXT_WIDTH as usize
    {
        rt::fprintf(w.fp(), c"\n".p(), rt::va!());
        0
    } else {
        current_line_length
    }
}

pub const TEXT_WIDTH: i32 = 100;

impl EmbeddedFileWriter {
    pub unsafe fn write_builtin(
        &self,
        w: Ptr<PlatformEmbeddedFileWriterBase>,
        blob: Ptr<EmbeddedData>,
        builtin: Builtin,
    ) {
        let is_default_variant =
            strcmp(self.embedded_variant.raw(), DEFAULT_EMBEDDED_VARIANT.p().raw() as *const i8) == 0;
        rt::local!(builtin_symbol, array<i8, 256>);
        if is_default_variant {
            // Create nicer symbol names for the default mode.
            snprintf(span::from_array_mut(builtin_symbol), c"Builtins_%s".p(), rt::va!(Builtins::name(builtin)));
        } else {
            snprintf(
                span::from_array_mut(builtin_symbol),
                c"%s_Builtins_%s".p(),
                rt::va!(self.embedded_variant, Builtins::name(builtin)),
            );
        }
        // Labels created here will show up in backtraces. We check in
        // Isolate::set_embedded_blob that the blob layout remains unchanged, i.e.
        // that labels do not insert bytes into the middle of the blob byte
        // stream.
        w.declare_function_begin(builtin_symbol.data_mut(), blob.instruction_size_of(builtin));
        if self.builtin_marker_sources_id != 0 {
            // Depending on the kind of builtin we don't actually have line based source
            // information. To avoid gdb bleeding the line of the previous builtin into
            // this one we emit a marker <builtin> source line info.
            w.source_info(
                self.builtin_marker_sources_id,
                self.get_externally_compiled_filename(self.builtin_marker_sources_id),
                1,
            );
        }
        let builtin_id = builtin;
        let current_comments = self.code_comments.p().cast::<vector<u8, allocator<u8>>>().offset(builtin_id as isize);
        let current_positions =
            self.source_positions.p().cast::<vector<u8, allocator<u8>>>().offset(builtin_id as isize);
        // The code below interleaves bytes of assembly code for the builtin
        // function with source positions at the appropriate offsets.
        let vpos = Vector::with_data(current_positions.data(), current_positions.size());
        rt::local!(
            positions = SourcePositionTableIterator::construct_with_bytes(
                vpos,
                IterationFilter::ExternalOnly,
                FunctionEntryFilter::SkipFunctionEntry
            )
        );
        // Release builds must not contain debug infos.
        rt::check!(positions.done(), v8_fatal, c"positions.done()");
        // Some builtins (InterpreterPushArgsThenFastConstructFunction,
        // JSConstructStubGeneric) have entry points located in the middle of them, we
        // need to store their addresses since they are part of the list of allowed
        // return addresses in the deoptimizer.
        let current_labels =
            self.label_info.p().cast::<vector<LabelInfo, allocator<LabelInfo>>>().offset(builtin_id as isize);
        let label = current_labels.begin();
        let cmt_it = optional_3::<CodeCommentsIterator>::new();
        if !current_comments.empty() {
            cmt_it.emplace_3::<usize, _, _>(
                Ptr::to(&mut (current_comments.data().raw() as usize)),
                Ptr::to(&mut (current_comments.size() as u32)),
            );
        }
        let data = Ptr::new(blob.instruction_start_of(builtin) as *mut u8);
        let size = blob.padded_instruction_size_of(builtin);
        let mut i: u32 = 0;
        let mut next_source_pos_offset: u32 = if positions.done() { size } else { positions.code_offset() as u32 };
        let mut next_label_offset: u32 =
            if eq_wrap_iter(label, current_labels.end()) { size } else { label.offset as u32 };
        let mut next_cmt_offset: u32 = if cmt_it.to_bool_2() && cmt_it.arrow_mut_2().has_current() {
            cmt_it.arrow_mut_2().get_pc_offset()
        } else {
            size
        };
        let mut next_offset: u32 = 0;
        while i < size {
            if i == next_source_pos_offset {
                // Write source directive.
                w.source_info(
                    positions.source_position().external_file_id(),
                    self.get_externally_compiled_filename(positions.source_position().external_file_id()),
                    positions.source_position().external_line(),
                );
                positions.advance();
                next_source_pos_offset = if positions.done() { size } else { positions.code_offset() as u32 };
                check_ge!(next_source_pos_offset, i, c"next_source_pos_offset >= i");
            }
            if i == next_label_offset {
                self.write_builtin_labels(w, Ptr::to(&mut rt::scoped(string::new_copy(label.name.p())).0));
                label.post_inc(0);
                next_label_offset = if eq_wrap_iter(label, current_labels.end()) { size } else { label.offset as u32 };
                check_ge!(next_label_offset, i, c"next_label_offset >= i");
            }
            if i == next_cmt_offset {
                let comment = cmt_it.arrow_mut_2().get_comment();
                if strncmp(comment.raw(), c"CFI:".as_ptr(), 4) == 0 {
                    rt::scoped!(string, dir = string::with_value(comment.add(4), rt::zeroed!(allocator<i8>)));
                    let pos = dir.find_str(c" - ".p(), 0);
                    if pos != usize::MAX {
                        rt::object!(string, t = dir.substr(0, pos));
                        dir.assign_move(t);
                    }
                    rt::fprintf(w.fp(), c"%s\n".p(), rt::va!(dir.c_str()));
                } else {
                    w.comment(comment);
                }
                cmt_it.arrow_mut_2().next();
                next_cmt_offset = if cmt_it.to_bool_2() && cmt_it.arrow_mut_2().has_current() {
                    cmt_it.arrow_mut_2().get_pc_offset()
                } else {
                    size
                };
            }
            next_offset = next_source_pos_offset.min(next_label_offset).min(next_cmt_offset);
            Self::write_binary_contents_as_inline_assembly(w, data.offset(i as isize), next_offset.wrapping_sub(i));
            i = next_offset;
        }
        w.declare_function_end(builtin_symbol.data_mut());
    }

    pub unsafe fn write_builtin_labels(&self, w: Ptr<PlatformEmbeddedFileWriterBase>, name: Ptr<string>) {
        w.declare_label(name.c_str());
    }

    pub unsafe fn write_code_section(&self, w: Ptr<PlatformEmbeddedFileWriterBase>, blob: Ptr<EmbeddedData>) {
        if FlagValues::TORQUE_DWARF.to_value() {
            let fp = w.fp();
            rt::fprintf(fp, c".section .debug_line,\"\",@progbits\n".p(), rt::va!());
            rt::fprintf(fp, c".Lline_table_start0:\n".p(), rt::va!());
        }
        w.comment(c"The embedded blob code section starts here. It contains the builtin".p());
        w.comment(c"instruction streams.".p());
        w.section_text();
        // UMA needs an exposed function-type label at the start of the embedded
        // code section.
        w.declare_function_begin(*CODE_START_FOR_PROFILER_SYMBOL_NAME.p(), DUMMY_FUNCTION_LENGTH as u32);
        // The label must not be at the same address as the first builtin, insert
        // padding bytes.
        write_directive_or_separator(w, 0, DataDirective::Byte);
        w.dyn_hex_literal(DUMMY_FUNCTION_DATA as usize);
        w.newline();
        w.declare_function_end(*CODE_START_FOR_PROFILER_SYMBOL_NAME.p());
        w.align_to_code_alignment();
        {
            rt::object!(string, t = self.embedded_blob_code_symbol());
            w.declare_symbol_global(t.c_str());
        }
        {
            rt::object!(string, t = self.embedded_blob_code_symbol());
            w.dyn_declare_label_prolog(t.c_str());
        }
        {
            rt::object!(string, t = self.embedded_blob_code_symbol());
            w.declare_label(t.c_str());
        }
        const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
        for embedded_index in 0..crate::builtin_definitions::COUNT as u32 {
            let builtin = blob.get_builtin_id(embedded_index);
            self.write_builtin(w, blob, builtin);
        }
        w.dyn_align_to_page_size_if_needed();
        w.dyn_declare_label_epilogue();
        w.newline();
    }
}

/// UMA needs an exposed function-type label at the start of the embedded
/// code section.
pub static CODE_START_FOR_PROFILER_SYMBOL_NAME: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"v8_code_start_for_profiler_".as_ptr()));

pub const DUMMY_FUNCTION_LENGTH: i32 = 1;

pub const DUMMY_FUNCTION_DATA: i32 = 0xcc;

impl EmbeddedFileWriter {
    pub unsafe fn write_debug_section(&self, w: Ptr<PlatformEmbeddedFileWriterBase>, blob: Ptr<EmbeddedData>) {
        if !FlagValues::TORQUE_DWARF.to_value() {
            return;
        }
        let fp = w.fp();
        // 1. .debug_abbrev
        rt::fprintf(fp, c".section .debug_abbrev,\"\",@progbits\n".p(), rt::va!());
        rt::fprintf(fp, c".Ldebug_abbrev0:\n".p(), rt::va!());
        rt::fprintf(fp, c"  .byte 1\n".p(), rt::va!()); // Abbrev 1
        rt::fprintf(fp, c"  .byte 17\n".p(), rt::va!()); // DW_TAG_compile_unit
        rt::fprintf(fp, c"  .byte 1\n".p(), rt::va!()); // DW_CHILDREN_yes
        rt::fprintf(fp, c"  .byte 37\n".p(), rt::va!()); // DW_AT_producer
        rt::fprintf(fp, c"  .byte 14\n".p(), rt::va!()); // DW_FORM_strp
        rt::fprintf(fp, c"  .byte 19\n".p(), rt::va!()); // DW_AT_language
        rt::fprintf(fp, c"  .byte 5\n".p(), rt::va!()); // DW_FORM_data2
        rt::fprintf(fp, c"  .byte 3\n".p(), rt::va!()); // DW_AT_name
        rt::fprintf(fp, c"  .byte 14\n".p(), rt::va!()); // DW_FORM_strp
        rt::fprintf(fp, c"  .byte 16\n".p(), rt::va!()); // DW_AT_stmt_list
        rt::fprintf(fp, c"  .byte 23\n".p(), rt::va!()); // DW_FORM_sec_offset
        rt::fprintf(fp, c"  .byte 27\n".p(), rt::va!()); // DW_AT_comp_dir
        rt::fprintf(fp, c"  .byte 14\n".p(), rt::va!()); // DW_FORM_strp
        rt::fprintf(fp, c"  .byte 17\n".p(), rt::va!()); // DW_AT_low_pc
        rt::fprintf(fp, c"  .byte 1\n".p(), rt::va!()); // DW_FORM_addr
        rt::fprintf(fp, c"  .byte 18\n".p(), rt::va!()); // DW_AT_high_pc
        rt::fprintf(fp, c"  .byte 6\n".p(), rt::va!()); // DW_FORM_data4
        rt::fprintf(fp, c"  .byte 0\n".p(), rt::va!()); // EOM
        rt::fprintf(fp, c"  .byte 0\n".p(), rt::va!()); // EOM
        rt::fprintf(fp, c"  .byte 2\n".p(), rt::va!()); // Abbrev 2
        rt::fprintf(fp, c"  .byte 46\n".p(), rt::va!()); // DW_TAG_subprogram
        rt::fprintf(fp, c"  .byte 0\n".p(), rt::va!()); // DW_CHILDREN_no
        rt::fprintf(fp, c"  .byte 3\n".p(), rt::va!()); // DW_AT_name
        rt::fprintf(fp, c"  .byte 14\n".p(), rt::va!()); // DW_FORM_strp
        rt::fprintf(fp, c"  .byte 17\n".p(), rt::va!()); // DW_AT_low_pc
        rt::fprintf(fp, c"  .byte 1\n".p(), rt::va!()); // DW_FORM_addr
        rt::fprintf(fp, c"  .byte 18\n".p(), rt::va!()); // DW_AT_high_pc
        rt::fprintf(fp, c"  .byte 6\n".p(), rt::va!()); // DW_FORM_data4
        rt::fprintf(fp, c"  .byte 0\n".p(), rt::va!()); // EOM
        rt::fprintf(fp, c"  .byte 0\n".p(), rt::va!()); // EOM
        rt::fprintf(fp, c"  .byte 0\n".p(), rt::va!()); // End of abbrev
        // 2. .debug_info
        rt::fprintf(fp, c".section .debug_info,\"\",@progbits\n".p(), rt::va!());
        rt::fprintf(fp, c".Lcu_begin0:\n".p(), rt::va!());
        rt::fprintf(fp, c"  .long .Ldebug_info_end0 - .Ldebug_info_start0\n".p(), rt::va!()); // Length
        rt::fprintf(fp, c".Ldebug_info_start0:\n".p(), rt::va!());
        rt::fprintf(fp, c"  .short 4\n".p(), rt::va!()); // Version
        rt::fprintf(fp, c"  .long .debug_abbrev\n".p(), rt::va!()); // Abbrev offset
        rt::fprintf(fp, c"  .byte %d\n".p(), rt::va!(SYSTEM_POINTER_SIZE)); // Address size
        rt::fprintf(fp, c"  .byte 1\n".p(), rt::va!()); // Abbrev 1 (Compile Unit)
        rt::fprintf(fp, c"  .long .Linfo_string0\n".p(), rt::va!()); // Producer
        rt::fprintf(fp, c"  .short 2\n".p(), rt::va!()); // Language (C)
        rt::fprintf(fp, c"  .long .Linfo_string1\n".p(), rt::va!()); // Name
        rt::fprintf(fp, c"  .long .Lline_table_start0\n".p(), rt::va!()); // Stmt list
        rt::fprintf(fp, c"  .long .Linfo_string2\n".p(), rt::va!()); // Comp dir
        w.indented_data_directive(pointer_size_directive());
        {
            rt::object!(string, t = self.embedded_blob_code_symbol());
            rt::fprintf(fp, c"%s\n".p(), rt::va!(t.c_str()));
        } // Low PC
        rt::fprintf(fp, c"  .long %u\n".p(), rt::va!(blob.code_size())); // High PC
        let mut string_offset: i32 = 3; // We already have 3 strings in header!
        for embedded_index in 0..crate::builtin_definitions::COUNT as u32 {
            let builtin = blob.get_builtin_id(embedded_index);
            let name = Builtins::name(builtin);
            rt::fprintf(fp, c"  .byte 2\n".p(), rt::va!()); // Abbrev 2 (Subprogram)
            rt::fprintf(fp, c"  .long .Linfo_string%d\n".p(), rt::va!(string_offset));
            string_offset = string_offset.wrapping_add(1); // Name
            w.indented_data_directive(pointer_size_directive());
            rt::fprintf(fp, c"Builtins_%s\n".p(), rt::va!(name)); // Low PC
            rt::fprintf(fp, c"  .long %u\n".p(), rt::va!(blob.instruction_size_of(builtin))); // High PC
        }
        rt::fprintf(fp, c"  .byte 0\n".p(), rt::va!()); // End of children
        rt::fprintf(fp, c".Ldebug_info_end0:\n".p(), rt::va!());
        // 3. .debug_str
        rt::fprintf(fp, c".section .debug_str,\"MS\",@progbits,1\n".p(), rt::va!());
        rt::fprintf(fp, c".Linfo_string0:\n".p(), rt::va!());
        rt::fprintf(fp, c"  .asciz \"Torque\"\n".p(), rt::va!());
        rt::fprintf(fp, c".Linfo_string1:\n".p(), rt::va!());
        rt::fprintf(fp, c"  .asciz \"embedded.S\"\n".p(), rt::va!());
        rt::fprintf(fp, c".Linfo_string2:\n".p(), rt::va!());
        rt::fprintf(fp, c"  .asciz \".\"\n".p(), rt::va!());
        string_offset = 3;
        for embedded_index in 0..crate::builtin_definitions::COUNT as u32 {
            let builtin = blob.get_builtin_id(embedded_index);
            let name = Builtins::name(builtin);
            rt::fprintf(fp, c".Linfo_string%d:\n".p(), rt::va!(string_offset));
            string_offset = string_offset.wrapping_add(1);
            rt::fprintf(fp, c"  .asciz \"Builtins_%s\"\n".p(), rt::va!(name));
        }
        rt::fprintf(fp, c"\n".p(), rt::va!());
    }

    pub unsafe fn write_file_epilogue(&self, w: Ptr<PlatformEmbeddedFileWriterBase>, blob: Ptr<EmbeddedData>) {
        {
            rt::local!(embedded_blob_code_size_symbol, array<i8, 256>);
            snprintf(
                span::from_array_mut(embedded_blob_code_size_symbol),
                c"v8_%s_embedded_blob_code_size_".p(),
                rt::va!(self.embedded_variant),
            );
            w.comment(c"The size of the embedded blob code in bytes.".p());
            w.section_ro_data();
            w.align_to_data_alignment();
            w.declare_uint32(embedded_blob_code_size_symbol.data_mut(), blob.code_size());
            w.newline();
            rt::local!(embedded_blob_data_size_symbol, array<i8, 256>);
            snprintf(
                span::from_array_mut(embedded_blob_data_size_symbol),
                c"v8_%s_embedded_blob_data_size_".p(),
                rt::va!(self.embedded_variant),
            );
            w.comment(c"The size of the embedded blob data section in bytes.".p());
            w.declare_uint32(embedded_blob_data_size_symbol.data_mut(), blob.data_size());
            w.newline();
        }
        w.file_epilogue();
    }

    pub unsafe fn write_binary_contents_as_inline_assembly(
        w: Ptr<PlatformEmbeddedFileWriterBase>,
        data: Ptr<u8>,
        size: u32,
    ) {
        let mut current_line_length: i32 = 0;
        let mut i: u32 = 0;
        // Begin by writing out byte chunks.
        let directive = w.dyn_byte_chunk_data_directive();
        let byte_chunk_size = data_directive_size(directive);
        while i.wrapping_add(byte_chunk_size as u32) < size {
            current_line_length = write_directive_or_separator(w, current_line_length, directive);
            current_line_length = current_line_length.wrapping_add(w.dyn_write_byte_chunk(data.offset(i as isize)));
            current_line_length = write_line_end_if_needed(w, current_line_length, byte_chunk_size);
            i = i.wrapping_add(byte_chunk_size as u32);
        }
        if current_line_length != 0 {
            w.newline();
        }
        current_line_length = 0;
        // Write any trailing bytes one-by-one.
        while i < size {
            current_line_length = write_directive_or_separator(w, current_line_length, DataDirective::Byte);
            current_line_length =
                current_line_length.wrapping_add(w.dyn_hex_literal(*data.offset(i as isize) as usize));
            current_line_length = write_line_end_if_needed(w, current_line_length, 1);
            i += 1;
        }
        if current_line_length != 0 {
            w.newline();
        }
    }

    pub unsafe fn lookup_or_add_externally_compiled_filename(&self, filename: Ptr<i8>) -> i32 {
        let result = self.external_filenames.find_mut_less(filename.p());
        if ne(result, self.external_filenames.end_mut()) {
            return result.arrow().second;
        }
        let new_id = Self::external_filename_index_to_id(self.external_filenames.size() as i32);
        self.external_filenames
            .insert_pair_str(Ptr::to(&mut make_pair::<Ptr<Ptr<i8>>, Ptr<i32>, _, _, Ptr<i8>, i32>(filename, new_id)));
        self.external_filenames_by_index.push_back_copy(filename);
        // DCHECK_EQ(external_filenames_by_index.size(), external_filenames.size());
        new_id
    }

    pub unsafe fn get_externally_compiled_filename(&self, fileid: i32) -> Ptr<i8> {
        let index = Self::external_filename_id_to_index(fileid) as usize;
        rt::dcheck!(index >= 0);
        // DCHECK_LT(index, external_filenames_by_index.size());
        *self.external_filenames_by_index.index(index)
    }

    pub unsafe fn get_externally_compiled_filename_count(&self) -> i32 { self.external_filenames.size() as i32 }

    pub unsafe fn prepare_builtin_source_position_map(&self, builtins: Ptr<Builtins>) {
        let mut any_source_positions = false;
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            // Retrieve the SourcePositionTable and copy it.
            let code = builtins.code(builtin);
            if code.has_source_position_table() {
                let source_position_table = code.source_position_table();
                rt::scoped!(vector<u8, allocator<u8>>, data = vector::with_first_first(source_position_table.begin(), source_position_table.end()));
                if !data.empty() {
                    any_source_positions = true;
                }
                self.source_positions
                    .p()
                    .cast::<vector<u8, allocator<u8>>>()
                    .offset(builtin as isize)
                    .assign_value_vector_2(data.p());
            }
            // Also copy code comments if present.
            if code.code_comments_size() > 0 {
                rt::scoped!(vector<u8, allocator<u8>>, data = vector::with_first_first(Ptr::new(code.code_comments() as *mut u8), Ptr::new(code.code_comments() as *mut u8).offset(code.code_comments_size() as isize)));
                self.code_comments
                    .p()
                    .cast::<vector<u8, allocator<u8>>>()
                    .offset(builtin as isize)
                    .assign_value_vector_2(data.p());
            }
            inc(builtin.p());
        }
        if any_source_positions {
            self.m().builtin_marker_sources_id = self.lookup_or_add_externally_compiled_filename(c"<builtin>".p());
        }
    }
}
