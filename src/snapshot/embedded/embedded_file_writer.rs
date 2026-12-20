// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/embedded-file-writer.cc, src/snapshot/embedded/embedded-file-writer.h

use crate::imports::{exit, strcmp, strncmp};
use crate::lib::array::array;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::map::{MapI32String, MapIteratorI32String, ne};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::tree::TreeNodeI32String;
use crate::lib::utility::make_pair;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::base::logging::{check_ge_3, cmp_eq_impl_i32_lhs, v8_fatal};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::wrappers::fclose;
use crate::src::base::strings::sn_print_f;
use crate::src::base::vector::ConstVector;
use crate::src::builtins::builtins::{Builtin, Builtins, inc};
use crate::src::codegen::code_comments::CodeCommentsIterator;
use crate::src::codegen::source_position_table::{FunctionEntryFilter, IterationFilter, SourcePositionTableIterator};
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::flags::flags::FlagValues;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase, TrustedByteArray};
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::embedded::embedded_file_writer_interface::{
    DEFAULT_EMBEDDED_VARIANT, EmbeddedFileWriterInterface, LabelInfo,
};
use crate::src::snapshot::embedded::platform_embedded_file_writer_base::{
    DataDirective, PlatformEmbeddedFileWriterBase, data_directive_size, new_platform_embedded_file_writer,
    pointer_size_directive,
};
use crate::src::utils::utils::print_f;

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
    pub external_filenames_by_index: vector<*const i8, allocator<*const i8>>,
    /// Filename to use when source locations are missing.
    pub builtin_marker_sources_id: i32,
    /// The file to generate or nullptr.
    pub embedded_src_path: *const i8,
    /// The variant is only used in multi-snapshot builds and otherwise set to
    /// "Default".
    pub embedded_variant: *const i8,
    /// {target_arch} and {target_os} control the generated assembly format. Note
    /// these may differ from both host- and target-platforms specified through
    /// e.g. V8_OS_* and V8_TARGET_ARCH_* defines.
    pub target_arch: *const i8,
    pub target_os: *const i8,
}

impl EmbeddedFileWriter {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut EmbeddedFileWriterInterface) = EmbeddedFileWriterInterface::new();
        (*this).base.vptr = rt::table!(EMBEDDED_FILE_WRITER_VTABLE);
        rt::construct_array(
            &raw mut (*this).source_positions as *mut vector<u8, allocator<u8>>,
            rt::len(&raw const (*this).source_positions),
            |e_1| *e_1 = vector::<u8, allocator<u8>>::new(),
        );
        rt::construct_array(
            &raw mut (*this).code_comments as *mut vector<u8, allocator<u8>>,
            rt::len(&raw const (*this).code_comments),
            |e_2| *e_2 = vector::<u8, allocator<u8>>::new(),
        );
        rt::construct_array(
            &raw mut (*this).label_info as *mut vector<LabelInfo, allocator<LabelInfo>>,
            rt::len(&raw const (*this).label_info),
            |e_3| *e_3 = vector::<LabelInfo, allocator<LabelInfo>>::new(),
        );
        MapI32String::construct(&raw mut (*this).external_filenames);
        (*this).external_filenames_by_index = vector::<*const i8, allocator<*const i8>>::new();
        (*this).builtin_marker_sources_id = 0;
        (*this).embedded_src_path = std::ptr::null::<i8>();
        (*this).embedded_variant = DEFAULT_EMBEDDED_VARIANT.p() as *const i8;
        (*this).target_arch = std::ptr::null::<i8>();
        (*this).target_os = std::ptr::null::<i8>();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(EMBEDDED_FILE_WRITER_VTABLE);
        vector::<*const i8, allocator<*const i8>>::destroy(&raw mut (*this).external_filenames_by_index);
        MapI32String::destroy_3(&raw mut (*this).external_filenames);
        rt::destroy_array(
            &raw mut (*this).label_info as *mut vector<LabelInfo, allocator<LabelInfo>>,
            rt::len(&raw const (*this).label_info),
        );
        rt::destroy_array(
            &raw mut (*this).code_comments as *mut vector<u8, allocator<u8>>,
            rt::len(&raw const (*this).code_comments),
        );
        rt::destroy_array(
            &raw mut (*this).source_positions as *mut vector<u8, allocator<u8>>,
            rt::len(&raw const (*this).source_positions),
        );
    }

    #[inline]
    pub unsafe fn set_embedded_file(this: *mut Self, embedded_src_path: *const i8) {
        (*this).embedded_src_path = embedded_src_path;
    }

    #[inline]
    pub unsafe fn set_embedded_variant(this: *mut Self, embedded_variant: *const i8) {
        if embedded_variant.is_null() {
            return;
        }
        (*this).embedded_variant = embedded_variant;
    }

    #[inline]
    pub unsafe fn set_target_arch(this: *mut Self, target_arch: *const i8) { (*this).target_arch = target_arch; }

    #[inline]
    pub unsafe fn set_target_os(this: *mut Self, target_os: *const i8) { (*this).target_os = target_os; }

    #[inline]
    pub unsafe fn write_embedded(this: *const Self, blob: *const EmbeddedData) {
        Self::maybe_write_embedded_file(this, blob);
    }

    #[inline]
    pub unsafe fn maybe_write_embedded_file(this: *const Self, blob: *const EmbeddedData) {
        if (*this).embedded_src_path.is_null() {
            return;
        }
        let fp = Self::get_file_descriptor_or_die((*this).embedded_src_path);
        rt::scoped!(unique_ptr<PlatformEmbeddedFileWriterBase, default_delete<PlatformEmbeddedFileWriterBase>>, writer = new_platform_embedded_file_writer((*this).target_arch, (*this).target_os));
        PlatformEmbeddedFileWriterBase::set_file(writer.arrow(), fp);
        Self::write_file_prologue(this, writer.get());
        Self::write_external_filenames(this, writer.get());
        Self::write_data_section(this, writer.get(), blob);
        Self::write_code_section(this, writer.get(), blob);
        Self::write_debug_section(this, writer.get(), blob);
        Self::write_file_epilogue(this, writer.get(), blob);
        fclose(fp);
    }

    #[inline]
    pub unsafe fn get_file_descriptor_or_die(filename: *const i8) -> *mut IOFILE {
        let fp = OS::f_open(filename, c"w".as_ptr());
        if fp.is_null() {
            print_f(c"Unable to open file \"%s\" for writing.\n".as_ptr(), rt::va!(filename));
            exit(1);
        }
        fp
    }

    #[inline]
    pub unsafe fn write_file_prologue(this: *const Self, w: *mut PlatformEmbeddedFileWriterBase) {
        PlatformEmbeddedFileWriterBase::comment(w, c"Autogenerated file. Do not edit.".as_ptr());
        PlatformEmbeddedFileWriterBase::newline(w);
        PlatformEmbeddedFileWriterBase::file_prologue(w);
    }

    #[inline]
    pub unsafe fn write_external_filenames(this: *const Self, w: *mut PlatformEmbeddedFileWriterBase) {
        // Release builds must not contain debug infos.
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(
            vector::<*const i8, allocator<*const i8>>::size(&raw const (*this).external_filenames_by_index),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"external_filenames_by_index_.size() == 0");
        PlatformEmbeddedFileWriterBase::comment(
            w,
            c"Source positions in the embedded blob refer to filenames by id.".as_ptr(),
        );
        PlatformEmbeddedFileWriterBase::comment(w, c"Assembly directives here map the id to a filename.".as_ptr());
        PlatformEmbeddedFileWriterBase::newline(w);
        // Write external filenames.
        let size =
            vector::<*const i8, allocator<*const i8>>::size(&raw const (*this).external_filenames_by_index) as i32;
        for i in 0..size {
            PlatformEmbeddedFileWriterBase::declare_external_filename(
                w,
                Self::external_filename_index_to_id(i),
                *vector::<*const i8, allocator<*const i8>>::index(
                    &raw const (*this).external_filenames_by_index,
                    i as usize,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn embedded_blob_code_symbol(ret: *mut string, this: *const Self) {
        rt::local!(embedded_blob_code_symbol, array<i8, 256>);
        sn_print_f(
            <span<i8>>::from_array_mut::<array<i8, 256>, 256>(embedded_blob_code_symbol),
            c"v8_%s_embedded_blob_code_".as_ptr(),
            rt::va!((*this).embedded_variant),
        );
        *ret = string::with_s(array::<i8, 256>::data_mut(embedded_blob_code_symbol), rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn embedded_blob_data_symbol(ret: *mut string, this: *const Self) {
        rt::local!(embedded_blob_data_symbol, array<i8, 256>);
        sn_print_f(
            <span<i8>>::from_array_mut::<array<i8, 256>, 256>(embedded_blob_data_symbol),
            c"v8_%s_embedded_blob_data_".as_ptr(),
            rt::va!((*this).embedded_variant),
        );
        *ret = string::with_s(array::<i8, 256>::data_mut(embedded_blob_data_symbol), rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn write_data_section(
        this: *const Self,
        w: *mut PlatformEmbeddedFileWriterBase,
        blob: *const EmbeddedData,
    ) {
        PlatformEmbeddedFileWriterBase::comment(w, c"The embedded blob data section starts here.".as_ptr());
        PlatformEmbeddedFileWriterBase::section_ro_data(w);
        PlatformEmbeddedFileWriterBase::align_to_data_alignment(w);
        {
            rt::temp!(t, string);
            Self::embedded_blob_data_symbol(t.p(), this);
            PlatformEmbeddedFileWriterBase::declare_symbol_global(w, string::c_str(t.live()));
        }
        {
            rt::temp!(t, string);
            Self::embedded_blob_data_symbol(t.p(), this);
            PlatformEmbeddedFileWriterBase::dyn_declare_label_prolog(w, string::c_str(t.live()));
        }
        {
            rt::temp!(t, string);
            Self::embedded_blob_data_symbol(t.p(), this);
            PlatformEmbeddedFileWriterBase::declare_label(w, string::c_str(t.live()));
        }
        Self::write_binary_contents_as_inline_assembly(w, EmbeddedData::data(blob), EmbeddedData::data_size(blob));
        PlatformEmbeddedFileWriterBase::dyn_declare_label_epilogue(w);
        PlatformEmbeddedFileWriterBase::newline(w);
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
    unsafe fn destroy(this: *mut EmbeddedFileWriter) { EmbeddedFileWriter::destroy(this) }
}

pub static EMBEDDED_FILE_WRITER_VTABLE: rt::Const<(rt::VTable<EmbeddedFileWriterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbeddedFileWriterVtable {
            lookup_or_add_externally_compiled_filename: EmbeddedFileWriter::lookup_or_add_externally_compiled_filename,
            get_externally_compiled_filename: EmbeddedFileWriter::get_externally_compiled_filename,
            get_externally_compiled_filename_count: EmbeddedFileWriter::get_externally_compiled_filename_count,
            prepare_builtin_source_position_map: EmbeddedFileWriter::prepare_builtin_source_position_map,
        },
    },));

pub unsafe fn write_directive_or_separator(
    w: *mut PlatformEmbeddedFileWriterBase,
    current_line_length: i32,
    directive: DataDirective,
) -> i32 {
    let printed_chars: i32 = if current_line_length == 0 {
        PlatformEmbeddedFileWriterBase::indented_data_directive(w, directive)
    } else {
        rt::fprintf(PlatformEmbeddedFileWriterBase::fp(w), c",".as_ptr(), rt::va!())
    };
    current_line_length.wrapping_add(printed_chars)
}

pub unsafe fn write_line_end_if_needed(
    w: *mut PlatformEmbeddedFileWriterBase,
    current_line_length: i32,
    write_size: i32,
) -> i32 {
    // Check if adding ',0xFF...FF\n"' would force a line wrap. This doesn't use
    // the actual size of the string to be written to determine this so it's
    // more conservative than strictly needed.
    if (current_line_length as usize).wrapping_add(3).wrapping_add(write_size.wrapping_mul(2) as usize)
        > TEXT_WIDTH as usize
    {
        rt::fprintf(PlatformEmbeddedFileWriterBase::fp(w), c"\n".as_ptr(), rt::va!());
        0
    } else {
        current_line_length
    }
}

pub const TEXT_WIDTH: i32 = 100;

impl EmbeddedFileWriter {
    pub unsafe fn write_builtin(
        this: *const Self,
        w: *mut PlatformEmbeddedFileWriterBase,
        blob: *const EmbeddedData,
        builtin: Builtin,
    ) {
        let is_default_variant = strcmp((*this).embedded_variant, DEFAULT_EMBEDDED_VARIANT.p() as *const i8) == 0;
        rt::local!(builtin_symbol, array<i8, 256>);
        if is_default_variant {
            // Create nicer symbol names for the default mode.
            sn_print_f(
                <span<i8>>::from_array_mut::<array<i8, 256>, 256>(builtin_symbol),
                c"Builtins_%s".as_ptr(),
                rt::va!(Builtins::name(builtin)),
            );
        } else {
            sn_print_f(
                <span<i8>>::from_array_mut::<array<i8, 256>, 256>(builtin_symbol),
                c"%s_Builtins_%s".as_ptr(),
                rt::va!((*this).embedded_variant, Builtins::name(builtin)),
            );
        }
        // Labels created here will show up in backtraces. We check in
        // Isolate::set_embedded_blob that the blob layout remains unchanged, i.e.
        // that labels do not insert bytes into the middle of the blob byte
        // stream.
        PlatformEmbeddedFileWriterBase::declare_function_begin(
            w,
            array::<i8, 256>::data_mut(builtin_symbol),
            EmbeddedData::instruction_size_of(blob, builtin),
        );
        if (*this).builtin_marker_sources_id != 0 {
            // Depending on the kind of builtin we don't actually have line based source
            // information. To avoid gdb bleeding the line of the previous builtin into
            // this one we emit a marker <builtin> source line info.
            PlatformEmbeddedFileWriterBase::source_info(
                w,
                (*this).builtin_marker_sources_id,
                Self::get_externally_compiled_filename(this, (*this).builtin_marker_sources_id),
                1,
            );
        }
        let builtin_id = builtin;
        let current_comments =
            (&raw const (*this).code_comments as *const vector<u8, allocator<u8>>).offset(builtin_id as isize);
        let current_positions =
            (&raw const (*this).source_positions as *const vector<u8, allocator<u8>>).offset(builtin_id as isize);
        // The code below interleaves bytes of assembly code for the builtin
        // function with source positions at the appropriate offsets.
        let vpos = ConstVector::<u8>::with_data(
            vector::<u8, allocator<u8>>::data(current_positions),
            vector::<u8, allocator<u8>>::size(current_positions),
        );
        rt::local!(
            positions = SourcePositionTableIterator::construct_with_bytes(
                vpos,
                IterationFilter::ExternalOnly,
                FunctionEntryFilter::SkipFunctionEntry
            )
        );
        // Release builds must not contain debug infos.
        rt::check!(SourcePositionTableIterator::done(positions), v8_fatal, c"positions.done()");
        // Some builtins (InterpreterPushArgsThenFastConstructFunction,
        // JSConstructStubGeneric) have entry points located in the middle of them, we
        // need to store their addresses since they are part of the list of allowed
        // return addresses in the deoptimizer.
        let current_labels = (&raw const (*this).label_info as *const vector<LabelInfo, allocator<LabelInfo>>)
            .offset(builtin_id as isize);
        let mut label = vector::<LabelInfo, allocator<LabelInfo>>::begin(current_labels);
        let mut cmt_it = optional::<CodeCommentsIterator>::new();
        if !vector::<u8, allocator<u8>>::empty(current_comments) {
            optional::<CodeCommentsIterator>::emplace_2::<usize, u32, usize>(
                &raw mut cmt_it,
                &mut (vector::<u8, allocator<u8>>::data(current_comments) as usize),
                &mut (vector::<u8, allocator<u8>>::size(current_comments) as u32),
            );
        }
        let data = EmbeddedData::instruction_start_of(blob, builtin) as *const u8;
        let size = EmbeddedData::padded_instruction_size_of(blob, builtin);
        let mut i: u32 = 0;
        let mut next_source_pos_offset: u32 = if SourcePositionTableIterator::done(positions) {
            size
        } else {
            SourcePositionTableIterator::code_offset(positions) as u32
        };
        let mut next_label_offset: u32 = if eq_wrap_iter_wrap_iter::<LabelInfo>(
            label,
            vector::<LabelInfo, allocator<LabelInfo>>::end(current_labels),
        ) {
            size
        } else {
            (*label.arrow()).offset as u32
        };
        let mut next_cmt_offset: u32 = if optional::<CodeCommentsIterator>::to_bool_2(&raw const cmt_it)
            && CodeCommentsIterator::has_current(optional::<CodeCommentsIterator>::arrow_mut(&raw mut cmt_it))
        {
            CodeCommentsIterator::get_pc_offset(optional::<CodeCommentsIterator>::arrow_mut(&raw mut cmt_it))
        } else {
            size
        };
        let mut next_offset: u32 = 0;
        while i < size {
            if i == next_source_pos_offset {
                // Write source directive.
                PlatformEmbeddedFileWriterBase::source_info(
                    w,
                    SourcePositionTableIterator::source_position(positions).external_file_id(),
                    Self::get_externally_compiled_filename(
                        this,
                        SourcePositionTableIterator::source_position(positions).external_file_id(),
                    ),
                    SourcePositionTableIterator::source_position(positions).external_line(),
                );
                SourcePositionTableIterator::advance(positions);
                next_source_pos_offset = if SourcePositionTableIterator::done(positions) {
                    size
                } else {
                    SourcePositionTableIterator::code_offset(positions) as u32
                };
                check_ge_3!(next_source_pos_offset, i, c"next_source_pos_offset >= i");
            }
            if i == next_label_offset {
                Self::write_builtin_labels(
                    this,
                    w,
                    &mut rt::scoped(string::new_copy(&raw const (*label.arrow()).name)).0,
                );
                __wrap_iter::<*const LabelInfo>::post_inc(&raw mut label, 0);
                next_label_offset = if eq_wrap_iter_wrap_iter::<LabelInfo>(
                    label,
                    vector::<LabelInfo, allocator<LabelInfo>>::end(current_labels),
                ) {
                    size
                } else {
                    (*label.arrow()).offset as u32
                };
                check_ge_3!(next_label_offset, i, c"next_label_offset >= i");
            }
            if i == next_cmt_offset {
                let comment =
                    CodeCommentsIterator::get_comment(optional::<CodeCommentsIterator>::arrow_mut(&raw mut cmt_it));
                if strncmp(comment, c"CFI:".as_ptr(), 4) == 0 {
                    rt::scoped!(string, dir = string::with_s(comment.add(4), rt::zeroed!(allocator<i8>)));
                    let pos = string::find_str(&raw const dir, c" - ".as_ptr(), 0);
                    if pos != usize::MAX {
                        {
                            rt::temp!(t, string);
                            string::substr(t.p(), &raw const dir, 0, pos);
                            string::assign_move(&raw mut dir, t.live());
                        }
                    }
                    rt::fprintf(
                        PlatformEmbeddedFileWriterBase::fp(w),
                        c"%s\n".as_ptr(),
                        rt::va!(string::c_str(&raw const dir)),
                    );
                } else {
                    PlatformEmbeddedFileWriterBase::comment(w, comment);
                }
                CodeCommentsIterator::next(optional::<CodeCommentsIterator>::arrow_mut(&raw mut cmt_it));
                next_cmt_offset = if optional::<CodeCommentsIterator>::to_bool_2(&raw const cmt_it)
                    && CodeCommentsIterator::has_current(optional::<CodeCommentsIterator>::arrow_mut(&raw mut cmt_it))
                {
                    CodeCommentsIterator::get_pc_offset(optional::<CodeCommentsIterator>::arrow_mut(&raw mut cmt_it))
                } else {
                    size
                };
            }
            next_offset = next_source_pos_offset.min(next_label_offset).min(next_cmt_offset);
            Self::write_binary_contents_as_inline_assembly(w, data.offset(i as isize), next_offset.wrapping_sub(i));
            i = next_offset;
        }
        PlatformEmbeddedFileWriterBase::declare_function_end(w, array::<i8, 256>::data_mut(builtin_symbol));
    }

    pub unsafe fn write_builtin_labels(this: *const Self, w: *mut PlatformEmbeddedFileWriterBase, name: *mut string) {
        PlatformEmbeddedFileWriterBase::declare_label(w, string::c_str(name));
    }

    pub unsafe fn write_code_section(
        this: *const Self,
        w: *mut PlatformEmbeddedFileWriterBase,
        blob: *const EmbeddedData,
    ) {
        if FlagValues::TORQUE_DWARF.to_bool() {
            let fp = PlatformEmbeddedFileWriterBase::fp(w);
            rt::fprintf(fp, c".section .debug_line,\"\",@progbits\n".as_ptr(), rt::va!());
            rt::fprintf(fp, c".Lline_table_start0:\n".as_ptr(), rt::va!());
        }
        PlatformEmbeddedFileWriterBase::comment(
            w,
            c"The embedded blob code section starts here. It contains the builtin".as_ptr(),
        );
        PlatformEmbeddedFileWriterBase::comment(w, c"instruction streams.".as_ptr());
        PlatformEmbeddedFileWriterBase::section_text(w);
        // UMA needs an exposed function-type label at the start of the embedded
        // code section.
        PlatformEmbeddedFileWriterBase::declare_function_begin(
            w,
            *CODE_START_FOR_PROFILER_SYMBOL_NAME.p(),
            DUMMY_FUNCTION_LENGTH as u32,
        );
        // The label must not be at the same address as the first builtin, insert
        // padding bytes.
        write_directive_or_separator(w, 0, DataDirective::Byte);
        PlatformEmbeddedFileWriterBase::dyn_hex_literal(w, DUMMY_FUNCTION_DATA as usize);
        PlatformEmbeddedFileWriterBase::newline(w);
        PlatformEmbeddedFileWriterBase::declare_function_end(w, *CODE_START_FOR_PROFILER_SYMBOL_NAME.p());
        PlatformEmbeddedFileWriterBase::align_to_code_alignment(w);
        {
            rt::temp!(t, string);
            Self::embedded_blob_code_symbol(t.p(), this);
            PlatformEmbeddedFileWriterBase::declare_symbol_global(w, string::c_str(t.live()));
        }
        {
            rt::temp!(t, string);
            Self::embedded_blob_code_symbol(t.p(), this);
            PlatformEmbeddedFileWriterBase::dyn_declare_label_prolog(w, string::c_str(t.live()));
        }
        {
            rt::temp!(t, string);
            Self::embedded_blob_code_symbol(t.p(), this);
            PlatformEmbeddedFileWriterBase::declare_label(w, string::c_str(t.live()));
        }
        const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
        for embedded_index in 0..crate::builtin_definitions::COUNT as u32 {
            let builtin = EmbeddedData::get_builtin_id(blob, embedded_index);
            Self::write_builtin(this, w, blob, builtin);
        }
        PlatformEmbeddedFileWriterBase::dyn_align_to_page_size_if_needed(w);
        PlatformEmbeddedFileWriterBase::dyn_declare_label_epilogue(w);
        PlatformEmbeddedFileWriterBase::newline(w);
    }
}

/// UMA needs an exposed function-type label at the start of the embedded
/// code section.
pub static CODE_START_FOR_PROFILER_SYMBOL_NAME: rt::Global<*const i8> =
    rt::Global::new(c"v8_code_start_for_profiler_".as_ptr());

pub const DUMMY_FUNCTION_LENGTH: i32 = 1;

pub const DUMMY_FUNCTION_DATA: i32 = 0xcc;

impl EmbeddedFileWriter {
    pub unsafe fn write_debug_section(
        this: *const Self,
        w: *mut PlatformEmbeddedFileWriterBase,
        blob: *const EmbeddedData,
    ) {
        if !FlagValues::TORQUE_DWARF.to_bool() {
            return;
        }
        let fp = PlatformEmbeddedFileWriterBase::fp(w);
        // 1. .debug_abbrev
        rt::fprintf(fp, c".section .debug_abbrev,\"\",@progbits\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c".Ldebug_abbrev0:\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c"  .byte 1\n".as_ptr(), rt::va!()); // Abbrev 1
        rt::fprintf(fp, c"  .byte 17\n".as_ptr(), rt::va!()); // DW_TAG_compile_unit
        rt::fprintf(fp, c"  .byte 1\n".as_ptr(), rt::va!()); // DW_CHILDREN_yes
        rt::fprintf(fp, c"  .byte 37\n".as_ptr(), rt::va!()); // DW_AT_producer
        rt::fprintf(fp, c"  .byte 14\n".as_ptr(), rt::va!()); // DW_FORM_strp
        rt::fprintf(fp, c"  .byte 19\n".as_ptr(), rt::va!()); // DW_AT_language
        rt::fprintf(fp, c"  .byte 5\n".as_ptr(), rt::va!()); // DW_FORM_data2
        rt::fprintf(fp, c"  .byte 3\n".as_ptr(), rt::va!()); // DW_AT_name
        rt::fprintf(fp, c"  .byte 14\n".as_ptr(), rt::va!()); // DW_FORM_strp
        rt::fprintf(fp, c"  .byte 16\n".as_ptr(), rt::va!()); // DW_AT_stmt_list
        rt::fprintf(fp, c"  .byte 23\n".as_ptr(), rt::va!()); // DW_FORM_sec_offset
        rt::fprintf(fp, c"  .byte 27\n".as_ptr(), rt::va!()); // DW_AT_comp_dir
        rt::fprintf(fp, c"  .byte 14\n".as_ptr(), rt::va!()); // DW_FORM_strp
        rt::fprintf(fp, c"  .byte 17\n".as_ptr(), rt::va!()); // DW_AT_low_pc
        rt::fprintf(fp, c"  .byte 1\n".as_ptr(), rt::va!()); // DW_FORM_addr
        rt::fprintf(fp, c"  .byte 18\n".as_ptr(), rt::va!()); // DW_AT_high_pc
        rt::fprintf(fp, c"  .byte 6\n".as_ptr(), rt::va!()); // DW_FORM_data4
        rt::fprintf(fp, c"  .byte 0\n".as_ptr(), rt::va!()); // EOM
        rt::fprintf(fp, c"  .byte 0\n".as_ptr(), rt::va!()); // EOM
        rt::fprintf(fp, c"  .byte 2\n".as_ptr(), rt::va!()); // Abbrev 2
        rt::fprintf(fp, c"  .byte 46\n".as_ptr(), rt::va!()); // DW_TAG_subprogram
        rt::fprintf(fp, c"  .byte 0\n".as_ptr(), rt::va!()); // DW_CHILDREN_no
        rt::fprintf(fp, c"  .byte 3\n".as_ptr(), rt::va!()); // DW_AT_name
        rt::fprintf(fp, c"  .byte 14\n".as_ptr(), rt::va!()); // DW_FORM_strp
        rt::fprintf(fp, c"  .byte 17\n".as_ptr(), rt::va!()); // DW_AT_low_pc
        rt::fprintf(fp, c"  .byte 1\n".as_ptr(), rt::va!()); // DW_FORM_addr
        rt::fprintf(fp, c"  .byte 18\n".as_ptr(), rt::va!()); // DW_AT_high_pc
        rt::fprintf(fp, c"  .byte 6\n".as_ptr(), rt::va!()); // DW_FORM_data4
        rt::fprintf(fp, c"  .byte 0\n".as_ptr(), rt::va!()); // EOM
        rt::fprintf(fp, c"  .byte 0\n".as_ptr(), rt::va!()); // EOM
        rt::fprintf(fp, c"  .byte 0\n".as_ptr(), rt::va!()); // End of abbrev
        // 2. .debug_info
        rt::fprintf(fp, c".section .debug_info,\"\",@progbits\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c".Lcu_begin0:\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c"  .long .Ldebug_info_end0 - .Ldebug_info_start0\n".as_ptr(), rt::va!()); // Length
        rt::fprintf(fp, c".Ldebug_info_start0:\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c"  .short 4\n".as_ptr(), rt::va!()); // Version
        rt::fprintf(fp, c"  .long .debug_abbrev\n".as_ptr(), rt::va!()); // Abbrev offset
        rt::fprintf(fp, c"  .byte %d\n".as_ptr(), rt::va!(SYSTEM_POINTER_SIZE)); // Address size
        rt::fprintf(fp, c"  .byte 1\n".as_ptr(), rt::va!()); // Abbrev 1 (Compile Unit)
        rt::fprintf(fp, c"  .long .Linfo_string0\n".as_ptr(), rt::va!()); // Producer
        rt::fprintf(fp, c"  .short 2\n".as_ptr(), rt::va!()); // Language (C)
        rt::fprintf(fp, c"  .long .Linfo_string1\n".as_ptr(), rt::va!()); // Name
        rt::fprintf(fp, c"  .long .Lline_table_start0\n".as_ptr(), rt::va!()); // Stmt list
        rt::fprintf(fp, c"  .long .Linfo_string2\n".as_ptr(), rt::va!()); // Comp dir
        PlatformEmbeddedFileWriterBase::indented_data_directive(w, pointer_size_directive());
        {
            rt::temp!(t, string);
            rt::fprintf(
                fp,
                c"%s\n".as_ptr(),
                rt::va!(string::c_str({
                    Self::embedded_blob_code_symbol(t.p(), this);
                    t.live()
                })),
            );
        } // Low PC
        rt::fprintf(fp, c"  .long %u\n".as_ptr(), rt::va!(EmbeddedData::code_size(blob))); // High PC
        let mut string_offset: i32 = 3; // We already have 3 strings in header!
        for embedded_index in 0..crate::builtin_definitions::COUNT as u32 {
            let builtin = EmbeddedData::get_builtin_id(blob, embedded_index);
            let name = Builtins::name(builtin);
            rt::fprintf(fp, c"  .byte 2\n".as_ptr(), rt::va!()); // Abbrev 2 (Subprogram)
            rt::fprintf(fp, c"  .long .Linfo_string%d\n".as_ptr(), rt::va!(string_offset));
            string_offset = string_offset.wrapping_add(1); // Name
            PlatformEmbeddedFileWriterBase::indented_data_directive(w, pointer_size_directive());
            rt::fprintf(fp, c"Builtins_%s\n".as_ptr(), rt::va!(name)); // Low PC
            rt::fprintf(fp, c"  .long %u\n".as_ptr(), rt::va!(EmbeddedData::instruction_size_of(blob, builtin))); // High PC
        }
        rt::fprintf(fp, c"  .byte 0\n".as_ptr(), rt::va!()); // End of children
        rt::fprintf(fp, c".Ldebug_info_end0:\n".as_ptr(), rt::va!());
        // 3. .debug_str
        rt::fprintf(fp, c".section .debug_str,\"MS\",@progbits,1\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c".Linfo_string0:\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c"  .asciz \"Torque\"\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c".Linfo_string1:\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c"  .asciz \"embedded.S\"\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c".Linfo_string2:\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c"  .asciz \".\"\n".as_ptr(), rt::va!());
        string_offset = 3;
        for embedded_index in 0..crate::builtin_definitions::COUNT as u32 {
            let builtin = EmbeddedData::get_builtin_id(blob, embedded_index);
            let name = Builtins::name(builtin);
            rt::fprintf(fp, c".Linfo_string%d:\n".as_ptr(), rt::va!(string_offset));
            string_offset = string_offset.wrapping_add(1);
            rt::fprintf(fp, c"  .asciz \"Builtins_%s\"\n".as_ptr(), rt::va!(name));
        }
        rt::fprintf(fp, c"\n".as_ptr(), rt::va!());
    }

    pub unsafe fn write_file_epilogue(
        this: *const Self,
        w: *mut PlatformEmbeddedFileWriterBase,
        blob: *const EmbeddedData,
    ) {
        {
            rt::local!(embedded_blob_code_size_symbol, array<i8, 256>);
            sn_print_f(
                <span<i8>>::from_array_mut::<array<i8, 256>, 256>(embedded_blob_code_size_symbol),
                c"v8_%s_embedded_blob_code_size_".as_ptr(),
                rt::va!((*this).embedded_variant),
            );
            PlatformEmbeddedFileWriterBase::comment(w, c"The size of the embedded blob code in bytes.".as_ptr());
            PlatformEmbeddedFileWriterBase::section_ro_data(w);
            PlatformEmbeddedFileWriterBase::align_to_data_alignment(w);
            PlatformEmbeddedFileWriterBase::declare_uint32(
                w,
                array::<i8, 256>::data_mut(embedded_blob_code_size_symbol),
                EmbeddedData::code_size(blob),
            );
            PlatformEmbeddedFileWriterBase::newline(w);
            rt::local!(embedded_blob_data_size_symbol, array<i8, 256>);
            sn_print_f(
                <span<i8>>::from_array_mut::<array<i8, 256>, 256>(embedded_blob_data_size_symbol),
                c"v8_%s_embedded_blob_data_size_".as_ptr(),
                rt::va!((*this).embedded_variant),
            );
            PlatformEmbeddedFileWriterBase::comment(
                w,
                c"The size of the embedded blob data section in bytes.".as_ptr(),
            );
            PlatformEmbeddedFileWriterBase::declare_uint32(
                w,
                array::<i8, 256>::data_mut(embedded_blob_data_size_symbol),
                EmbeddedData::data_size(blob),
            );
            PlatformEmbeddedFileWriterBase::newline(w);
        }
        PlatformEmbeddedFileWriterBase::file_epilogue(w);
    }

    pub unsafe fn write_binary_contents_as_inline_assembly(
        w: *mut PlatformEmbeddedFileWriterBase,
        data: *const u8,
        size: u32,
    ) {
        let mut current_line_length: i32 = 0;
        let mut i: u32 = 0;
        // Begin by writing out byte chunks.
        let directive = PlatformEmbeddedFileWriterBase::dyn_byte_chunk_data_directive(w);
        let byte_chunk_size = data_directive_size(directive);
        while i.wrapping_add(byte_chunk_size as u32) < size {
            current_line_length = write_directive_or_separator(w, current_line_length, directive);
            current_line_length = current_line_length
                .wrapping_add(PlatformEmbeddedFileWriterBase::dyn_write_byte_chunk(w, data.offset(i as isize)));
            current_line_length = write_line_end_if_needed(w, current_line_length, byte_chunk_size);
            i = i.wrapping_add(byte_chunk_size as u32);
        }
        if current_line_length != 0 {
            PlatformEmbeddedFileWriterBase::newline(w);
        }
        current_line_length = 0;
        // Write any trailing bytes one-by-one.
        while i < size {
            current_line_length = write_directive_or_separator(w, current_line_length, DataDirective::Byte);
            current_line_length = current_line_length
                .wrapping_add(PlatformEmbeddedFileWriterBase::dyn_hex_literal(w, *data.offset(i as isize) as usize));
            current_line_length = write_line_end_if_needed(w, current_line_length, 1);
            i += 1;
        }
        if current_line_length != 0 {
            PlatformEmbeddedFileWriterBase::newline(w);
        }
    }

    pub unsafe fn lookup_or_add_externally_compiled_filename(this: *mut Self, filename: *const i8) -> i32 {
        let result = MapI32String::find_mut_less_str(&raw mut (*this).external_filenames, &raw const filename);
        if ne::<string, i32, TreeNodeI32String>(result, MapI32String::end_mut(&raw mut (*this).external_filenames)) {
            return (*MapIteratorI32String::arrow(&raw const result)).second;
        }
        let new_id =
            Self::external_filename_index_to_id(MapI32String::size(&raw const (*this).external_filenames) as i32);
        MapI32String::insert_pair(
            &raw mut (*this).external_filenames,
            &mut make_pair::<*const i8, i32>(filename, new_id),
        );
        vector::<*const i8, allocator<*const i8>>::push_back_copy(
            &raw mut (*this).external_filenames_by_index,
            filename,
        );
        new_id
    }

    pub unsafe fn get_externally_compiled_filename(this: *const Self, fileid: i32) -> *const i8 {
        let index = Self::external_filename_id_to_index(fileid) as usize;
        *vector::<*const i8, allocator<*const i8>>::index(&raw const (*this).external_filenames_by_index, index)
    }

    pub unsafe fn get_externally_compiled_filename_count(this: *const Self) -> i32 {
        MapI32String::size(&raw const (*this).external_filenames) as i32
    }

    pub unsafe fn prepare_builtin_source_position_map(this: *mut Self, builtins: *mut Builtins) {
        let mut any_source_positions = false;
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            // Retrieve the SourcePositionTable and copy it.
            let code = Builtins::code(builtins, builtin);
            if Code::has_source_position_table(code.arrow()) {
                let source_position_table = Code::source_position_table(code.arrow());
                rt::scoped!(vector<u8, allocator<u8>>, data = vector::<u8, allocator<u8>>::with_first_first_2::<*mut u8>(PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(source_position_table.arrow() as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>), PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::end(source_position_table.arrow() as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>)));
                if !vector::<u8, allocator<u8>>::empty(&raw const data) {
                    any_source_positions = true;
                }
                vector::<u8, allocator<u8>>::assign_x_vector(
                    (&raw mut (*this).source_positions as *mut vector<u8, allocator<u8>>).offset(builtin as isize),
                    &raw const data,
                );
            }
            // Also copy code comments if present.
            if Code::code_comments_size(code.arrow()) > 0 {
                rt::scoped!(vector<u8, allocator<u8>>, data = vector::<u8, allocator<u8>>::with_first_first_2::<*mut u8>(Code::code_comments(code.arrow()) as *mut u8, (Code::code_comments(code.arrow()) as *mut u8).offset(Code::code_comments_size(code.arrow()) as isize)));
                vector::<u8, allocator<u8>>::assign_x_vector(
                    (&raw mut (*this).code_comments as *mut vector<u8, allocator<u8>>).offset(builtin as isize),
                    &raw const data,
                );
            }
            inc(&raw mut builtin);
        }
        if any_source_positions {
            (*this).builtin_marker_sources_id =
                Self::lookup_or_add_externally_compiled_filename(this, c"<builtin>".as_ptr());
        }
    }
}
