// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/embedded-file-writer.cc, src/snapshot/embedded/embedded-file-writer.h

use crate::imports::{exit, strcmp, strncmp};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_iterator_988f};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair_const_string_i32};
use crate::lib::__vector::vector::{__Cr_vector_LabelInfo_a1a71, vector_JsType, vector_const_i8_ptr};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_string_i32};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::opaque::__value_type_string_i32;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::wrappers::Fclose;
use crate::src::base::strings::SNPrintF;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::builtins::builtins::{Builtin, Builtins, op_inc};
use crate::src::builtins::copies::src::base::logging::CmpGEImpl_u32_u32;
use crate::src::codegen::code_comments::CodeCommentsIterator;
use crate::src::codegen::source_position_table::SourcePositionTableIterator;
use crate::src::common::globals::kSystemPointerSize;
use crate::src::copies::base::logging::CmpEQImpl_usize_i32;
use crate::src::flags::flags::FlagValues;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_primitive_array::PrimitiveArrayBase_TrustedByteArray_4388;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::embedded::embedded_file_writer_interface::{
    EmbeddedFileWriterInterface, LabelInfo, kDefaultEmbeddedVariant,
};
use crate::src::snapshot::embedded::platform_embedded_file_writer_base::{
    DataDirective, DataDirectiveSize, NewPlatformEmbeddedFileWriter, PlatformEmbeddedFileWriterBase,
    PlatformEmbeddedFileWriterBase_vtable, PointerSizeDirective, kByte,
};
use crate::src::utils::utils::PrintF;

pub unsafe fn WriteDirectiveOrSeparator(
    w: *mut PlatformEmbeddedFileWriterBase,
    current_line_length: i32,
    directive: DataDirective,
) -> i32 {
    let printed_chars: i32 = if current_line_length == 0 {
        ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).IndentedDataDirective)(w, directive)
    } else {
        rt::fprintf(PlatformEmbeddedFileWriterBase::fp(w), c",".as_ptr(), rt::va!())
    };
    current_line_length.wrapping_add(printed_chars)
}

pub unsafe fn WriteLineEndIfNeeded(
    w: *mut PlatformEmbeddedFileWriterBase,
    current_line_length: i32,
    write_size: i32,
) -> i32 {
    // Check if adding ',0xFF...FF\n"' would force a line wrap. This doesn't use
    // the actual size of the string to be written to determine this so it's
    // more conservative than strictly needed.
    if (current_line_length as usize).wrapping_add(3).wrapping_add(write_size.wrapping_mul(2) as usize)
        > WriteLineEndIfNeeded_kTextWidth as usize
    {
        rt::fprintf(PlatformEmbeddedFileWriterBase::fp(w), c"\n".as_ptr(), rt::va!());
        0
    } else {
        current_line_length
    }
}

pub const WriteLineEndIfNeeded_kTextWidth: i32 = 100;

impl EmbeddedFileWriter {
    pub unsafe fn WriteBuiltin(
        this: *const Self,
        w: *mut PlatformEmbeddedFileWriterBase,
        blob: *const EmbeddedData,
        builtin: Builtin,
    ) {
        let is_default_variant = strcmp((*this).embedded_variant_, kDefaultEmbeddedVariant.p() as *const i8) == 0;
        rt::local!(builtin_symbol, __Cr_array_b7f31<i8, 256>);
        if is_default_variant {
            // Create nicer symbol names for the default mode.
            SNPrintF(
                <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<256>(builtin_symbol),
                c"Builtins_%s".as_ptr(),
                rt::va!(Builtins::name(builtin)),
            );
        } else {
            SNPrintF(
                <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<256>(builtin_symbol),
                c"%s_Builtins_%s".as_ptr(),
                rt::va!((*this).embedded_variant_, Builtins::name(builtin)),
            );
        }
        // Labels created here will show up in backtraces. We check in
        // Isolate::SetEmbeddedBlob that the blob layout remains unchanged, i.e.
        // that labels do not insert bytes into the middle of the blob byte
        // stream.
        ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).DeclareFunctionBegin)(
            w,
            __Cr_array_b7f31::<i8, 256>::data(builtin_symbol),
            EmbeddedData::InstructionSizeOf(blob, builtin),
        );
        if (*this).builtin_marker_sources_id_ != 0 {
            // Depending on the kind of builtin we don't actually have line based source
            // information. To avoid gdb bleeding the line of the previous builtin into
            // this one we emit a marker <builtin> source line info.
            ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).SourceInfo)(
                w,
                (*this).builtin_marker_sources_id_,
                Self::GetExternallyCompiledFilename(this, (*this).builtin_marker_sources_id_),
                1,
            );
        }
        let builtin_id = builtin;
        let current_comments = (&raw const (*this).code_comments_ as *const vector_JsType).offset(builtin_id as isize);
        let current_positions =
            (&raw const (*this).source_positions_ as *const vector_JsType).offset(builtin_id as isize);
        // The code below interleaves bytes of assembly code for the builtin
        // function with source positions at the appropriate offsets.
        let vpos = base_Vector_d161b::<u8>::new_T_usize(
            vector_JsType::data_const(current_positions),
            vector_JsType::size(current_positions),
        );
        rt::local!(positions, SourcePositionTableIterator);
        SourcePositionTableIterator::ctor(
            positions,
            vpos,
            SourcePositionTableIterator::kExternalOnly,
            SourcePositionTableIterator::kSkipFunctionEntry,
        );
        // Release builds must not contain debug infos.
        rt::check!(SourcePositionTableIterator::done(positions), V8_Fatal, c"positions.done()");
        // Some builtins (InterpreterPushArgsThenFastConstructFunction,
        // JSConstructStubGeneric) have entry points located in the middle of them, we
        // need to store their addresses since they are part of the list of allowed
        // return addresses in the deoptimizer.
        let current_labels =
            (&raw const (*this).label_info_ as *const __Cr_vector_LabelInfo_a1a71).offset(builtin_id as isize);
        let mut label = __Cr_vector_LabelInfo_a1a71::begin_const(current_labels);
        let mut cmt_it = __Cr_optional_15d95::<CodeCommentsIterator>::__Cr_new_0c043();
        if !vector_JsType::empty(current_comments) {
            __Cr_optional_15d95::<CodeCommentsIterator>::emplace_usize_u32_0(
                &raw mut cmt_it,
                &mut (vector_JsType::data_const(current_comments) as usize),
                &mut (vector_JsType::size(current_comments) as u32),
            );
        }
        let data = EmbeddedData::InstructionStartOf(blob, builtin) as *const u8;
        let size = EmbeddedData::PaddedInstructionSizeOf(blob, builtin);
        let mut i: u32 = 0;
        let mut next_source_pos_offset: u32 = if SourcePositionTableIterator::done(positions) {
            size
        } else {
            SourcePositionTableIterator::code_offset(positions) as u32
        };
        let mut next_label_offset: u32 =
            if __Cr_op_eq_T_T_1f82b::<LabelInfo>(label, __Cr_vector_LabelInfo_a1a71::end_const(current_labels)) {
                size
            } else {
                (*label.op_arrow()).offset as u32
            };
        let mut next_cmt_offset: u32 =
            if __Cr_optional_15d95::<CodeCommentsIterator>::__Cr_to_bool_const_7821f(&raw const cmt_it)
                && CodeCommentsIterator::HasCurrent(__Cr_optional_15d95::<CodeCommentsIterator>::__Cr_op_arrow_35013(
                    &raw mut cmt_it,
                ))
            {
                CodeCommentsIterator::GetPCOffset(__Cr_optional_15d95::<CodeCommentsIterator>::__Cr_op_arrow_35013(
                    &raw mut cmt_it,
                ))
            } else {
                size
            };
        let mut next_offset: u32 = 0;
        while i < size {
            if i == next_source_pos_offset {
                // Write source directive.
                ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).SourceInfo)(
                    w,
                    SourcePositionTableIterator::source_position(positions).ExternalFileId(),
                    Self::GetExternallyCompiledFilename(
                        this,
                        SourcePositionTableIterator::source_position(positions).ExternalFileId(),
                    ),
                    SourcePositionTableIterator::source_position(positions).ExternalLine(),
                );
                SourcePositionTableIterator::Advance(positions);
                next_source_pos_offset = if SourcePositionTableIterator::done(positions) {
                    size
                } else {
                    SourcePositionTableIterator::code_offset(positions) as u32
                };
                let _cmp = CmpGEImpl_u32_u32(next_source_pos_offset, i);
                rt::check!(_cmp, V8_Fatal, c"next_source_pos_offset >= i");
            }
            if i == next_label_offset {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const (*label.op_arrow()).name);
                    Self::WriteBuiltinLabels(this, w, t_1.live());
                }
                __wrap_iter::<*const LabelInfo>::__Cr_op_post_inc_i32_051b7(&raw mut label, 0);
                next_label_offset =
                    if __Cr_op_eq_T_T_1f82b::<LabelInfo>(label, __Cr_vector_LabelInfo_a1a71::end_const(current_labels))
                    {
                        size
                    } else {
                        (*label.op_arrow()).offset as u32
                    };
                let _cmp = CmpGEImpl_u32_u32(next_label_offset, i);
                rt::check!(_cmp, V8_Fatal, c"next_label_offset >= i");
            }
            if i == next_cmt_offset {
                let comment = CodeCommentsIterator::GetComment(
                    __Cr_optional_15d95::<CodeCommentsIterator>::__Cr_op_arrow_35013(&raw mut cmt_it),
                );
                if strncmp(comment, c"CFI:".as_ptr(), 4) == 0 {
                    rt::local!(dir, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(dir, comment.add(4), rt::zeroed!(allocator<i8>));
                    let _dir = rt::guard(dir);
                    let pos = <basic_string<i8>>::find_i8_ptr_usize_const(dir, c" - ".as_ptr(), 0);
                    if pos != usize::MAX {
                        {
                            rt::temp!(t_2, basic_string<i8>);
                            <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_2.p(), dir, 0, pos);
                            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(dir, t_2.live());
                        }
                    }
                    rt::fprintf(
                        PlatformEmbeddedFileWriterBase::fp(w),
                        c"%s\n".as_ptr(),
                        rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(dir)),
                    );
                } else {
                    ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).Comment)(w, comment);
                }
                CodeCommentsIterator::Next(__Cr_optional_15d95::<CodeCommentsIterator>::__Cr_op_arrow_35013(
                    &raw mut cmt_it,
                ));
                next_cmt_offset =
                    if __Cr_optional_15d95::<CodeCommentsIterator>::__Cr_to_bool_const_7821f(&raw const cmt_it)
                        && CodeCommentsIterator::HasCurrent(
                            __Cr_optional_15d95::<CodeCommentsIterator>::__Cr_op_arrow_35013(&raw mut cmt_it),
                        )
                    {
                        CodeCommentsIterator::GetPCOffset(
                            __Cr_optional_15d95::<CodeCommentsIterator>::__Cr_op_arrow_35013(&raw mut cmt_it),
                        )
                    } else {
                        size
                    };
            }
            next_offset = next_source_pos_offset.min(next_label_offset).min(next_cmt_offset);
            Self::WriteBinaryContentsAsInlineAssembly(w, data.offset(i as isize), next_offset.wrapping_sub(i));
            i = next_offset;
        }
        ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).DeclareFunctionEnd)(
            w,
            __Cr_array_b7f31::<i8, 256>::data(builtin_symbol),
        );
    }

    pub unsafe fn WriteBuiltinLabels(
        this: *const Self,
        w: *mut PlatformEmbeddedFileWriterBase,
        name: *mut basic_string<i8>,
    ) {
        ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).DeclareLabel)(
            w,
            <basic_string<i8>>::__Cr_c_str_const_e0295(name),
        );
    }

    pub unsafe fn WriteCodeSection(
        this: *const Self,
        w: *mut PlatformEmbeddedFileWriterBase,
        blob: *const EmbeddedData,
    ) {
        if FlagValues::torque_dwarf.to_bool() {
            let fp = PlatformEmbeddedFileWriterBase::fp(w);
            rt::fprintf(fp, c".section .debug_line,\"\",@progbits\n".as_ptr(), rt::va!());
            rt::fprintf(fp, c".Lline_table_start0:\n".as_ptr(), rt::va!());
        }
        ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).Comment)(
            w,
            c"The embedded blob code section starts here. It contains the builtin".as_ptr(),
        );
        ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).Comment)(w, c"instruction streams.".as_ptr());
        ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).SectionText)(w);
        // UMA needs an exposed function-type label at the start of the embedded
        // code section.
        ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).DeclareFunctionBegin)(
            w,
            *EmbeddedFileWriter_WriteCodeSection_kCodeStartForProfilerSymbolName.p(),
            EmbeddedFileWriter_WriteCodeSection_kDummyFunctionLength as u32,
        );
        // The label must not be at the same address as the first builtin, insert
        // padding bytes.
        WriteDirectiveOrSeparator(w, 0, kByte);
        ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).HexLiteral)(
            w,
            EmbeddedFileWriter_WriteCodeSection_kDummyFunctionData as usize,
        );
        PlatformEmbeddedFileWriterBase::Newline(w);
        ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).DeclareFunctionEnd)(
            w,
            *EmbeddedFileWriter_WriteCodeSection_kCodeStartForProfilerSymbolName.p(),
        );
        ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).AlignToCodeAlignment)(w);
        {
            rt::temp!(t_1, basic_string<i8>);
            ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).DeclareSymbolGlobal)(
                w,
                <basic_string<i8>>::__Cr_c_str_const_e0295({
                    Self::EmbeddedBlobCodeSymbol(t_1.p(), this);
                    t_1.live()
                }),
            );
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).DeclareLabelProlog)(
                w,
                <basic_string<i8>>::__Cr_c_str_const_e0295({
                    Self::EmbeddedBlobCodeSymbol(t_2.p(), this);
                    t_2.live()
                }),
            );
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).DeclareLabel)(
                w,
                <basic_string<i8>>::__Cr_c_str_const_e0295({
                    Self::EmbeddedBlobCodeSymbol(t_3.p(), this);
                    t_3.live()
                }),
            );
        }
        const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
        for embedded_index in 0..crate::builtin_definitions::COUNT as u32 {
            let builtin = EmbeddedData::GetBuiltinId(blob, embedded_index);
            Self::WriteBuiltin(this, w, blob, builtin);
        }
        ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).AlignToPageSizeIfNeeded)(w);
        ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).DeclareLabelEpilogue)(w);
        PlatformEmbeddedFileWriterBase::Newline(w);
    }
}

/// UMA needs an exposed function-type label at the start of the embedded
/// code section.
pub static EmbeddedFileWriter_WriteCodeSection_kCodeStartForProfilerSymbolName: rt::Global<*const i8> =
    rt::Global::new(c"v8_code_start_for_profiler_".as_ptr());

pub const EmbeddedFileWriter_WriteCodeSection_kDummyFunctionLength: i32 = 1;

pub const EmbeddedFileWriter_WriteCodeSection_kDummyFunctionData: i32 = 0xcc;

impl EmbeddedFileWriter {
    pub unsafe fn WriteDebugSection(
        this: *const Self,
        w: *mut PlatformEmbeddedFileWriterBase,
        blob: *const EmbeddedData,
    ) {
        if !FlagValues::torque_dwarf.to_bool() {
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
        rt::fprintf(fp, c"  .byte %d\n".as_ptr(), rt::va!(kSystemPointerSize)); // Address size
        rt::fprintf(fp, c"  .byte 1\n".as_ptr(), rt::va!()); // Abbrev 1 (Compile Unit)
        rt::fprintf(fp, c"  .long .Linfo_string0\n".as_ptr(), rt::va!()); // Producer
        rt::fprintf(fp, c"  .short 2\n".as_ptr(), rt::va!()); // Language (C)
        rt::fprintf(fp, c"  .long .Linfo_string1\n".as_ptr(), rt::va!()); // Name
        rt::fprintf(fp, c"  .long .Lline_table_start0\n".as_ptr(), rt::va!()); // Stmt list
        rt::fprintf(fp, c"  .long .Linfo_string2\n".as_ptr(), rt::va!()); // Comp dir
        ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).IndentedDataDirective)(
            w,
            PointerSizeDirective(),
        );
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::fprintf(
                fp,
                c"%s\n".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    Self::EmbeddedBlobCodeSymbol(t_1.p(), this);
                    t_1.live()
                })),
            );
        } // Low PC
        rt::fprintf(fp, c"  .long %u\n".as_ptr(), rt::va!(EmbeddedData::code_size(blob))); // High PC
        let mut string_offset: i32 = 3; // We already have 3 strings in header!
        for embedded_index in 0..crate::builtin_definitions::COUNT as u32 {
            let builtin = EmbeddedData::GetBuiltinId(blob, embedded_index);
            let name = Builtins::name(builtin);
            rt::fprintf(fp, c"  .byte 2\n".as_ptr(), rt::va!()); // Abbrev 2 (Subprogram)
            rt::fprintf(fp, c"  .long .Linfo_string%d\n".as_ptr(), rt::va!(string_offset));
            string_offset = string_offset.wrapping_add(1); // Name
            ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).IndentedDataDirective)(
                w,
                PointerSizeDirective(),
            );
            rt::fprintf(fp, c"Builtins_%s\n".as_ptr(), rt::va!(name)); // Low PC
            rt::fprintf(fp, c"  .long %u\n".as_ptr(), rt::va!(EmbeddedData::InstructionSizeOf(blob, builtin))); // High PC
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
            let builtin = EmbeddedData::GetBuiltinId(blob, embedded_index);
            let name = Builtins::name(builtin);
            rt::fprintf(fp, c".Linfo_string%d:\n".as_ptr(), rt::va!(string_offset));
            string_offset = string_offset.wrapping_add(1);
            rt::fprintf(fp, c"  .asciz \"Builtins_%s\"\n".as_ptr(), rt::va!(name));
        }
        rt::fprintf(fp, c"\n".as_ptr(), rt::va!());
    }

    pub unsafe fn WriteFileEpilogue(
        this: *const Self,
        w: *mut PlatformEmbeddedFileWriterBase,
        blob: *const EmbeddedData,
    ) {
        {
            rt::local!(embedded_blob_code_size_symbol, __Cr_array_b7f31<i8, 256>);
            SNPrintF(
                <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<256>(embedded_blob_code_size_symbol),
                c"v8_%s_embedded_blob_code_size_".as_ptr(),
                rt::va!((*this).embedded_variant_),
            );
            ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).Comment)(
                w,
                c"The size of the embedded blob code in bytes.".as_ptr(),
            );
            ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).SectionRoData)(w);
            ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).AlignToDataAlignment)(w);
            ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).DeclareUint32)(
                w,
                __Cr_array_b7f31::<i8, 256>::data(embedded_blob_code_size_symbol),
                EmbeddedData::code_size(blob),
            );
            PlatformEmbeddedFileWriterBase::Newline(w);
            rt::local!(embedded_blob_data_size_symbol, __Cr_array_b7f31<i8, 256>);
            SNPrintF(
                <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<256>(embedded_blob_data_size_symbol),
                c"v8_%s_embedded_blob_data_size_".as_ptr(),
                rt::va!((*this).embedded_variant_),
            );
            ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).Comment)(
                w,
                c"The size of the embedded blob data section in bytes.".as_ptr(),
            );
            ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).DeclareUint32)(
                w,
                __Cr_array_b7f31::<i8, 256>::data(embedded_blob_data_size_symbol),
                EmbeddedData::data_size(blob),
            );
            PlatformEmbeddedFileWriterBase::Newline(w);
        }
        ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).FileEpilogue)(w);
    }

    pub unsafe fn WriteBinaryContentsAsInlineAssembly(
        w: *mut PlatformEmbeddedFileWriterBase,
        data: *const u8,
        size: u32,
    ) {
        let mut current_line_length: i32 = 0;
        let mut i: u32 = 0;
        // Begin by writing out byte chunks.
        let directive: DataDirective =
            ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).ByteChunkDataDirective)(w);
        let byte_chunk_size = DataDirectiveSize(directive);
        while i.wrapping_add(byte_chunk_size as u32) < size {
            current_line_length = WriteDirectiveOrSeparator(w, current_line_length, directive);
            current_line_length =
                current_line_length.wrapping_add(((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable))
                    .WriteByteChunk)(w, data.offset(i as isize)));
            current_line_length = WriteLineEndIfNeeded(w, current_line_length, byte_chunk_size);
            i = i.wrapping_add(byte_chunk_size as u32);
        }
        if current_line_length != 0 {
            PlatformEmbeddedFileWriterBase::Newline(w);
        }
        current_line_length = 0;
        // Write any trailing bytes one-by-one.
        while i < size {
            current_line_length = WriteDirectiveOrSeparator(w, current_line_length, kByte);
            current_line_length =
                current_line_length.wrapping_add(((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable))
                    .HexLiteral)(w, *data.offset(i as isize) as usize));
            current_line_length = WriteLineEndIfNeeded(w, current_line_length, 1);
            i = i.wrapping_add(1);
        }
        if current_line_length != 0 {
            PlatformEmbeddedFileWriterBase::Newline(w);
        }
    }

    pub unsafe fn LookupOrAddExternallyCompiledFilename(this: *mut Self, filename: *const i8) -> i32 {
        let result = map_string_i32::find_i8_ptr_ref(&raw mut (*this).external_filenames_, &raw const filename);
        if __Cr_op_ne_T_T_c0603::<
            basic_string<i8>,
            i32,
            __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>,
        >(
            result,
            map_string_i32::end::<__Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>>(
                &raw mut (*this).external_filenames_,
            ),
        ) {
            return (*__map_iterator::<__tree_iterator_988f>::__Cr_op_arrow_const_f7497(&raw const result)).second;
        }
        let new_id =
            Self::ExternalFilenameIndexToId(map_string_i32::size(&raw const (*this).external_filenames_) as i32);
        map_string_i32::insert_pair_const_i8_ptr_i32_0(
            &raw mut (*this).external_filenames_,
            &mut __Cr_make_pair_T_T_525_9be21::<*const i8, i32>(filename, new_id),
        );
        vector_const_i8_ptr::__Cr_push_back_T_7444b(&raw mut (*this).external_filenames_by_index_, filename);
        new_id
    }

    pub unsafe fn GetExternallyCompiledFilename(this: *const Self, fileid: i32) -> *const i8 {
        let index = Self::ExternalFilenameIdToIndex(fileid) as usize;
        *vector_const_i8_ptr::op_index_const(&raw const (*this).external_filenames_by_index_, index)
    }

    pub unsafe fn GetExternallyCompiledFilenameCount(this: *const Self) -> i32 {
        map_string_i32::size(&raw const (*this).external_filenames_) as i32
    }

    pub unsafe fn PrepareBuiltinSourcePositionMap(this: *mut Self, builtins: *mut Builtins) {
        let mut any_source_positions = false;
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            // Retrieve the SourcePositionTable and copy it.
            let code = Builtins::code(builtins, builtin);
            if Code::has_source_position_table(code.op_arrow()) {
                let source_position_table = Code::source_position_table(code.op_arrow());
                rt::local!(data, vector_JsType);
                vector_JsType::__Cr_ctor_T_T_211_fca0f(
                    data,
                    PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
                        source_position_table.op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
                    ),
                    PrimitiveArrayBase_TrustedByteArray_4388::internal_end_d0304(
                        source_position_table.op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
                    ),
                );
                let _data = rt::guard(data);
                if !vector_JsType::empty(data) {
                    any_source_positions = true;
                }
                vector_JsType::__Cr_op_assign_T_d372b(
                    (&raw mut (*this).source_positions_ as *mut vector_JsType).offset(builtin as isize),
                    data,
                );
            }
            // Also copy code comments if present.
            if Code::code_comments_size(code.op_arrow()) > 0 {
                rt::local!(data, vector_JsType);
                vector_JsType::__Cr_ctor_T_T_211_fca0f(
                    data,
                    Code::code_comments(code.op_arrow()) as *mut u8,
                    (Code::code_comments(code.op_arrow()) as *mut u8)
                        .offset(Code::code_comments_size(code.op_arrow()) as isize),
                );
                let _data_2 = rt::guard(data);
                vector_JsType::__Cr_op_assign_T_d372b(
                    (&raw mut (*this).code_comments_ as *mut vector_JsType).offset(builtin as isize),
                    data,
                );
            }
            op_inc(&raw mut builtin);
        }
        if any_source_positions {
            (*this).builtin_marker_sources_id_ =
                Self::LookupOrAddExternallyCompiledFilename(this, c"<builtin>".as_ptr());
        }
    }
}

/// Generates the embedded.S file which is later compiled into the final v8
/// binary. Its contents are exported through two symbols:
///
/// v8_<variant>_embedded_blob_ (intptr_t):
///     a pointer to the start of the embedded blob.
/// v8_<variant>_embedded_blob_size_ (uint32_t):
///     size of the embedded blob in bytes.
///
/// The variant is usually "Default" but can be modified in multisnapshot builds.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbeddedFileWriter_vtable {
    pub LookupOrAddExternallyCompiledFilename: unsafe fn(*mut EmbeddedFileWriter, *const i8) -> i32,
    pub GetExternallyCompiledFilename: unsafe fn(*const EmbeddedFileWriter, i32) -> *const i8,
    pub GetExternallyCompiledFilenameCount: unsafe fn(*const EmbeddedFileWriter) -> i32,
    pub PrepareBuiltinSourcePositionMap: unsafe fn(*mut EmbeddedFileWriter, *mut Builtins),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbeddedFileWriter {
    pub base: EmbeddedFileWriterInterface,
    pub source_positions_: [vector_JsType; crate::builtin_definitions::COUNT as usize],
    pub code_comments_: [vector_JsType; crate::builtin_definitions::COUNT as usize],
    pub label_info_: [__Cr_vector_LabelInfo_a1a71; crate::builtin_definitions::COUNT as usize],
    pub external_filenames_: map_string_i32,
    pub external_filenames_by_index_: vector_const_i8_ptr,
    /// Filename to use when source locations are missing.
    pub builtin_marker_sources_id_: i32,
    /// The file to generate or nullptr.
    pub embedded_src_path_: *const i8,
    /// The variant is only used in multi-snapshot builds and otherwise set to
    /// "Default".
    pub embedded_variant_: *const i8,
    /// {target_arch} and {target_os} control the generated assembly format. Note
    /// these may differ from both host- and target-platforms specified through
    /// e.g. V8_OS_* and V8_TARGET_ARCH_* defines.
    pub target_arch_: *const i8,
    pub target_os_: *const i8,
}

impl rt::Destroy for EmbeddedFileWriter {
    #[inline(always)]
    unsafe fn destroy(this: *mut EmbeddedFileWriter) { EmbeddedFileWriter::dtor(this) }
}

pub static EmbeddedFileWriter_VTABLE: rt::Const<(rt::VTable<EmbeddedFileWriter_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbeddedFileWriter_vtable {
            LookupOrAddExternallyCompiledFilename: EmbeddedFileWriter::LookupOrAddExternallyCompiledFilename,
            GetExternallyCompiledFilename: EmbeddedFileWriter::GetExternallyCompiledFilename,
            GetExternallyCompiledFilenameCount: EmbeddedFileWriter::GetExternallyCompiledFilenameCount,
            PrepareBuiltinSourcePositionMap: EmbeddedFileWriter::PrepareBuiltinSourcePositionMap,
        },
    },));

impl EmbeddedFileWriter {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut EmbeddedFileWriterInterface) = EmbeddedFileWriterInterface::new();
        (*this).base.vptr = &raw const EmbeddedFileWriter_VTABLE.0.0.slots as *const rt::Table;
        rt::construct_array(
            &raw mut (*this).source_positions_ as *mut vector_JsType,
            rt::len(&raw const (*this).source_positions_),
            |e_1| *e_1 = vector_JsType::new(),
        );
        rt::construct_array(
            &raw mut (*this).code_comments_ as *mut vector_JsType,
            rt::len(&raw const (*this).code_comments_),
            |e_2| *e_2 = vector_JsType::new(),
        );
        rt::construct_array(
            &raw mut (*this).label_info_ as *mut __Cr_vector_LabelInfo_a1a71,
            rt::len(&raw const (*this).label_info_),
            |e_3| *e_3 = __Cr_vector_LabelInfo_a1a71::new(),
        );
        map_string_i32::ctor(&raw mut (*this).external_filenames_);
        (*this).external_filenames_by_index_ = vector_const_i8_ptr::new();
        (*this).builtin_marker_sources_id_ = 0;
        (*this).embedded_src_path_ = std::ptr::null::<i8>();
        (*this).embedded_variant_ = kDefaultEmbeddedVariant.p() as *const i8;
        (*this).target_arch_ = std::ptr::null::<i8>();
        (*this).target_os_ = std::ptr::null::<i8>();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const EmbeddedFileWriter_VTABLE.0.0.slots as *const rt::Table;
        vector_const_i8_ptr::__Cr_dtor_6810b(&raw mut (*this).external_filenames_by_index_);
        map_string_i32::__Cr_dtor_10063(&raw mut (*this).external_filenames_);
        rt::destroy_array(
            &raw mut (*this).label_info_ as *mut __Cr_vector_LabelInfo_a1a71,
            rt::len(&raw const (*this).label_info_),
        );
        rt::destroy_array(
            &raw mut (*this).code_comments_ as *mut vector_JsType,
            rt::len(&raw const (*this).code_comments_),
        );
        rt::destroy_array(
            &raw mut (*this).source_positions_ as *mut vector_JsType,
            rt::len(&raw const (*this).source_positions_),
        );
    }

    #[inline]
    pub unsafe fn SetEmbeddedFile(this: *mut Self, embedded_src_path: *const i8) {
        (*this).embedded_src_path_ = embedded_src_path;
    }

    #[inline]
    pub unsafe fn SetEmbeddedVariant(this: *mut Self, embedded_variant: *const i8) {
        if embedded_variant.is_null() {
            return;
        }
        (*this).embedded_variant_ = embedded_variant;
    }

    #[inline]
    pub unsafe fn SetTargetArch(this: *mut Self, target_arch: *const i8) { (*this).target_arch_ = target_arch; }

    #[inline]
    pub unsafe fn SetTargetOs(this: *mut Self, target_os: *const i8) { (*this).target_os_ = target_os; }

    #[inline]
    pub unsafe fn WriteEmbedded(this: *const Self, blob: *const EmbeddedData) {
        Self::MaybeWriteEmbeddedFile(this, blob);
    }

    #[inline]
    pub unsafe fn MaybeWriteEmbeddedFile(this: *const Self, blob: *const EmbeddedData) {
        if (*this).embedded_src_path_.is_null() {
            return;
        }
        let fp = Self::GetFileDescriptorOrDie((*this).embedded_src_path_);
        let mut writer = NewPlatformEmbeddedFileWriter((*this).target_arch_, (*this).target_os_);
        let _writer = rt::guard(&raw mut writer);
        PlatformEmbeddedFileWriterBase::SetFile(writer.op_arrow(), fp);
        Self::WriteFilePrologue(this, writer.get());
        Self::WriteExternalFilenames(this, writer.get());
        Self::WriteDataSection(this, writer.get(), blob);
        Self::WriteCodeSection(this, writer.get(), blob);
        Self::WriteDebugSection(this, writer.get(), blob);
        Self::WriteFileEpilogue(this, writer.get(), blob);
        Fclose(fp);
    }

    #[inline]
    pub unsafe fn GetFileDescriptorOrDie(filename: *const i8) -> *mut _IO_FILE {
        let fp = OS::FOpen(filename, c"w".as_ptr());
        if fp.is_null() {
            PrintF(c"Unable to open file \"%s\" for writing.\n".as_ptr(), rt::va!(filename));
            exit(1);
        }
        fp
    }

    #[inline]
    pub unsafe fn WriteFilePrologue(this: *const Self, w: *mut PlatformEmbeddedFileWriterBase) {
        ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).Comment)(
            w,
            c"Autogenerated file. Do not edit.".as_ptr(),
        );
        PlatformEmbeddedFileWriterBase::Newline(w);
        ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).FilePrologue)(w);
    }

    #[inline]
    pub unsafe fn WriteExternalFilenames(this: *const Self, w: *mut PlatformEmbeddedFileWriterBase) {
        // Release builds must not contain debug infos.
        let _cmp = CmpEQImpl_usize_i32(vector_const_i8_ptr::size(&raw const (*this).external_filenames_by_index_), 0);
        rt::check!(_cmp, V8_Fatal, c"external_filenames_by_index_.size() == 0");
        ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).Comment)(
            w,
            c"Source positions in the embedded blob refer to filenames by id.".as_ptr(),
        );
        ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).Comment)(
            w,
            c"Assembly directives here map the id to a filename.".as_ptr(),
        );
        PlatformEmbeddedFileWriterBase::Newline(w);
        // Write external filenames.
        let size = vector_const_i8_ptr::size(&raw const (*this).external_filenames_by_index_) as i32;
        for i in 0..size {
            ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).DeclareExternalFilename)(
                w,
                Self::ExternalFilenameIndexToId(i),
                *vector_const_i8_ptr::op_index_const(&raw const (*this).external_filenames_by_index_, i as usize),
            );
        }
    }

    #[inline]
    pub unsafe fn EmbeddedBlobCodeSymbol(ret: *mut basic_string<i8>, this: *const Self) {
        rt::local!(embedded_blob_code_symbol, __Cr_array_b7f31<i8, 256>);
        SNPrintF(
            <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<256>(embedded_blob_code_symbol),
            c"v8_%s_embedded_blob_code_".as_ptr(),
            rt::va!((*this).embedded_variant_),
        );
        <basic_string<i8>>::ctor_0(
            ret,
            __Cr_array_b7f31::<i8, 256>::data(embedded_blob_code_symbol),
            rt::zeroed!(allocator<i8>),
        );
    }

    #[inline]
    pub unsafe fn EmbeddedBlobDataSymbol(ret: *mut basic_string<i8>, this: *const Self) {
        rt::local!(embedded_blob_data_symbol, __Cr_array_b7f31<i8, 256>);
        SNPrintF(
            <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<256>(embedded_blob_data_symbol),
            c"v8_%s_embedded_blob_data_".as_ptr(),
            rt::va!((*this).embedded_variant_),
        );
        <basic_string<i8>>::ctor_0(
            ret,
            __Cr_array_b7f31::<i8, 256>::data(embedded_blob_data_symbol),
            rt::zeroed!(allocator<i8>),
        );
    }

    #[inline]
    pub unsafe fn WriteDataSection(
        this: *const Self,
        w: *mut PlatformEmbeddedFileWriterBase,
        blob: *const EmbeddedData,
    ) {
        ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).Comment)(
            w,
            c"The embedded blob data section starts here.".as_ptr(),
        );
        ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).SectionRoData)(w);
        ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).AlignToDataAlignment)(w);
        {
            rt::temp!(t_1, basic_string<i8>);
            ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).DeclareSymbolGlobal)(
                w,
                <basic_string<i8>>::__Cr_c_str_const_e0295({
                    Self::EmbeddedBlobDataSymbol(t_1.p(), this);
                    t_1.live()
                }),
            );
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).DeclareLabelProlog)(
                w,
                <basic_string<i8>>::__Cr_c_str_const_e0295({
                    Self::EmbeddedBlobDataSymbol(t_2.p(), this);
                    t_2.live()
                }),
            );
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).DeclareLabel)(
                w,
                <basic_string<i8>>::__Cr_c_str_const_e0295({
                    Self::EmbeddedBlobDataSymbol(t_3.p(), this);
                    t_3.live()
                }),
            );
        }
        Self::WriteBinaryContentsAsInlineAssembly(w, EmbeddedData::data(blob), EmbeddedData::data_size(blob));
        ((**(w as *const *const PlatformEmbeddedFileWriterBase_vtable)).DeclareLabelEpilogue)(w);
        PlatformEmbeddedFileWriterBase::Newline(w);
    }

    /// In assembly directives, filename ids need to begin with 1.
    pub const kFirstExternalFilenameId: i32 = 1;

    #[inline]
    pub unsafe fn ExternalFilenameIndexToId(index: i32) -> i32 { Self::kFirstExternalFilenameId.wrapping_add(index) }

    #[inline]
    pub unsafe fn ExternalFilenameIdToIndex(id: i32) -> i32 { id.wrapping_sub(Self::kFirstExternalFilenameId) }
}
