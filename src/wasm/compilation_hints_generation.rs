// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/compilation-hints-generation.cc

use crate::imports::{fwrite, log2_f64};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_BigO, vector_WasmFunction};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_95895, unordered_map_u32_FunctionTypeFeedback, unordered_map_u32_vector_u32,
};
use crate::lib::unordered_set::unordered_set_u32;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::wrappers::Fclose;
use crate::src::base::strings::SNPrintF;
use crate::src::base::unique_array::{UniqueArray, UniqueCopyOf_ZoneBuffer};
use crate::src::flags::flags::v8_flags;
use crate::src::utils::utils::PrintF;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::{
    kCallTargetsString, kCompilationPriorityString, kInstructionFrequenciesString, kUnknownSectionCode,
};
use crate::src::wasm::wasm_module::{CallSiteFeedback, FunctionTypeFeedback, GetWireBytesHash, WasmModule};
use crate::src::wasm::wasm_module_builder::ZoneBuffer;

pub unsafe fn EmitCompilationHintsToBuffer(buffer: *mut ZoneBuffer, native_module: *mut NativeModule) {
    let module = NativeModule::module(native_module);
    let _compilation_hints_mutex_guard =
        rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(module as *mut WasmModule)).compilation_hints_mutex));
    let _type_feedback_mutex_guard =
        rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(module as *mut WasmModule)).type_feedback.mutex));
    // Do not emit the wasm-module prelude for now.
    // buffer.write_u32(kWasmMagic);
    // buffer.write_u32(kWasmVersion);

    // Emit the compilation-priority section.
    ZoneBuffer::write_u8(buffer, kUnknownSectionCode as u8);
    let section_size_offset = ZoneBuffer::reserve_u32v(buffer);
    let section_body_begin = ZoneBuffer::offset(buffer);
    ZoneBuffer::write_string(
        buffer,
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(kCompilationPriorityString.p() as *const i8),
    );
    let mut num_functions: u32 = 0;
    let num_functions_offset = ZoneBuffer::reserve_u32v(buffer);
    let mut func_index = (*module).num_imported_functions;
    while (func_index as usize) < vector_WasmFunction::size(&raw const (*module).functions) {
        {
            rt::local!(code_ref_scope, WasmCodeRefScope);
            WasmCodeRefScope::ctor(code_ref_scope);
            let _code_ref_scope = rt::guard(code_ref_scope);
            let code = NativeModule::GetCode(native_module, func_index);
            if !code.is_null() {
                if !WasmCode::is_liftoff(code) {
                    PrintF(c"You're holding it wrong! Don't call %%GenerateWasmCompilationHints after triggering tier-up!\n".as_ptr(), rt::va!());
                    // Adapted version of "CrashUnlessFuzzing".
                    rt::check!((*v8_flags.p()).fuzzing.to_bool(), V8_Fatal, c"v8_flags.fuzzing");
                    return;
                }
                // The function was compiled; emit a compilation-priority hint.
                num_functions = num_functions.wrapping_add(1);
                ZoneBuffer::write_u32v(buffer, func_index);
                ZoneBuffer::write_u8(buffer, 0); // Offset 0 for function-level hint.
                if unordered_set_u32::contains(
                    &raw const (*(module as *mut WasmModule)).marked_for_tierup,
                    &raw const func_index,
                ) {
                    // Function was marked for optimization; also emit optimization
                    // priority.
                    ZoneBuffer::write_u8(buffer, 2); // Hint size.
                    ZoneBuffer::write_u32v(buffer, 0); // Compilation priority.
                    ZoneBuffer::write_u32v(buffer, 0); // Optimization priority.
                } else {
                    ZoneBuffer::write_u8(buffer, 1); // Hint size.
                    ZoneBuffer::write_u32v(buffer, 0); // Compilation priority.
                }
            }
        }
        func_index = func_index.wrapping_add(1);
    }
    ZoneBuffer::patch_u32v(buffer, num_functions_offset, num_functions);
    ZoneBuffer::patch_u32v(
        buffer,
        section_size_offset,
        ZoneBuffer::offset(buffer).wrapping_sub(section_body_begin) as u32,
    );
    // Emit the instruction-frequency section.
    ZoneBuffer::write_u8(buffer, kUnknownSectionCode as u8);
    let section_size_offset = ZoneBuffer::reserve_u32v(buffer);
    let section_body_begin = ZoneBuffer::offset(buffer);
    ZoneBuffer::write_string(
        buffer,
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(kInstructionFrequenciesString.p() as *const i8),
    );
    let mut num_functions: u32 = 0;
    let num_functions_offset = ZoneBuffer::reserve_u32v(buffer);
    let feedback = &raw mut (*(module as *mut WasmModule)).type_feedback.feedback_for_function;
    let mut func_index = (*module).num_imported_functions;
    while (func_index as usize) < vector_WasmFunction::size(&raw const (*module).functions) {
        'next: {
            let it = unordered_map_u32_FunctionTypeFeedback::__Cr_find_u32_ref_b6466(feedback, &raw const func_index);
            if __Cr_op_eq_T_T_95895::<u32, FunctionTypeFeedback>(
                it,
                unordered_map_u32_FunctionTypeFeedback::end(feedback),
            ) {
                // No feedback.
                break 'next;
            }
            num_functions = num_functions.wrapping_add(1);
            ZoneBuffer::write_u32v(buffer, func_index);
            let feedback_for_function = &raw mut (*it.op_arrow()).second;
            ZoneBuffer::write_u32v(
                buffer,
                UniqueArray::<CallSiteFeedback, *mut CallSiteFeedback>::size(
                    &raw const (*feedback_for_function).feedback_vector,
                ) as u32,
            );
            let mut slot_index: usize = 0;
            while slot_index
                < UniqueArray::<CallSiteFeedback, *mut CallSiteFeedback>::size(
                    &raw const (*feedback_for_function).feedback_vector,
                )
            {
                let slot = UniqueArray::<CallSiteFeedback, *mut CallSiteFeedback>::base_op_index_usize_const_a2667(
                    &raw const (*feedback_for_function).feedback_vector,
                    slot_index,
                );
                let mut total_count_at_slot: i32 = 0;
                for call in 0..CallSiteFeedback::num_cases(slot) {
                    total_count_at_slot = total_count_at_slot.wrapping_add(CallSiteFeedback::call_count(slot, call));
                }
                let offset = *vector_BigO::op_index(
                    unordered_map_u32_vector_u32::__Cr_op_index_u32_ref_8cc31(
                        &raw mut (*(module as *mut WasmModule)).feedback_slots_to_wire_byte_offsets,
                        &raw const func_index,
                    ),
                    slot_index,
                );
                let relative_call_count = total_count_at_slot as f64 / (*feedback_for_function).num_invocations as f64;
                let log_relative_call_count: u8 = rt::f64_to_u8(log2_f64(relative_call_count) + 32.0).min(64).max(1);
                ZoneBuffer::write_u32v(buffer, offset);
                ZoneBuffer::write_u32v(buffer, 1); // Hint length.
                ZoneBuffer::write_u8(buffer, log_relative_call_count);
                slot_index = slot_index.wrapping_add(1);
            }
            ZoneBuffer::patch_u32v(
                buffer,
                section_size_offset,
                ZoneBuffer::offset(buffer).wrapping_sub(section_body_begin) as u32,
            );
            ZoneBuffer::patch_u32v(buffer, num_functions_offset, num_functions);
        }
        func_index = func_index.wrapping_add(1);
    }
    // Emit the call-targets section.
    ZoneBuffer::write_u8(buffer, kUnknownSectionCode as u8);
    let section_size_offset = ZoneBuffer::reserve_u32v(buffer);
    let section_body_begin = ZoneBuffer::offset(buffer);
    ZoneBuffer::write_string(
        buffer,
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(kCallTargetsString.p() as *const i8),
    );
    let mut num_functions: u32 = 0;
    let num_functions_offset = ZoneBuffer::reserve_u32v(buffer);
    let feedback = &raw mut (*(module as *mut WasmModule)).type_feedback.feedback_for_function;
    let mut func_index = (*module).num_imported_functions;
    while (func_index as usize) < vector_WasmFunction::size(&raw const (*module).functions) {
        'next: {
            let it = unordered_map_u32_FunctionTypeFeedback::__Cr_find_u32_ref_b6466(feedback, &raw const func_index);
            if __Cr_op_eq_T_T_95895::<u32, FunctionTypeFeedback>(
                it,
                unordered_map_u32_FunctionTypeFeedback::end(feedback),
            ) {
                // No feedback.
                break 'next;
            }
            num_functions = num_functions.wrapping_add(1);
            ZoneBuffer::write_u32v(buffer, func_index);
            let feedback_for_function = &raw mut (*it.op_arrow()).second;
            let mut num_hints: u32 = 0;
            let num_hints_offset = ZoneBuffer::reserve_u32v(buffer);
            let mut slot_index: usize = 0;
            while slot_index
                < UniqueArray::<CallSiteFeedback, *mut CallSiteFeedback>::size(
                    &raw const (*feedback_for_function).feedback_vector,
                )
            {
                'next2: {
                    if *UniqueArray::<u32, *mut u32>::base_op_index_usize_const_9276d(
                        &raw const (*feedback_for_function).call_targets,
                        slot_index,
                    ) != FunctionTypeFeedback::kCallIndirect
                        && *UniqueArray::<u32, *mut u32>::base_op_index_usize_const_9276d(
                            &raw const (*feedback_for_function).call_targets,
                            slot_index,
                        ) != FunctionTypeFeedback::kCallRef
                    {
                        // Direct call, do not emit call targets.
                        break 'next2;
                    }
                    let slot = UniqueArray::<CallSiteFeedback, *mut CallSiteFeedback>::base_op_index_usize_const_a2667(
                        &raw const (*feedback_for_function).feedback_vector,
                        slot_index,
                    );
                    if CallSiteFeedback::num_cases(slot) == 0 {
                        break 'next2;
                    }
                    num_hints = num_hints.wrapping_add(1);
                    let mut total_count_at_slot: i32 = 0;
                    for call in 0..CallSiteFeedback::num_cases(slot) {
                        total_count_at_slot =
                            total_count_at_slot.wrapping_add(CallSiteFeedback::call_count(slot, call));
                    }
                    let offset = *vector_BigO::op_index(
                        unordered_map_u32_vector_u32::__Cr_op_index_u32_ref_8cc31(
                            &raw mut (*(module as *mut WasmModule)).feedback_slots_to_wire_byte_offsets,
                            &raw const func_index,
                        ),
                        slot_index,
                    );
                    ZoneBuffer::write_u32v(buffer, offset);
                    let hint_size_offset = ZoneBuffer::reserve_u32v(buffer);
                    let hint_offset = ZoneBuffer::offset(buffer);
                    let mut call: i32 = 0;
                    while call < CallSiteFeedback::num_cases(slot) {
                        ZoneBuffer::write_u32v(buffer, CallSiteFeedback::function_index(slot, call) as u32);
                        ZoneBuffer::write_u32v(
                            buffer,
                            rt::f64_to_u32(rt::math::floor(
                                CallSiteFeedback::call_count(slot, call) as f64 * 1e02 / total_count_at_slot as f64,
                            )),
                        );
                        call = call.wrapping_add(1);
                    }
                    ZoneBuffer::patch_u32v(
                        buffer,
                        hint_size_offset,
                        ZoneBuffer::offset(buffer).wrapping_sub(hint_offset) as u32,
                    );
                }
                slot_index = slot_index.wrapping_add(1);
            }
            ZoneBuffer::patch_u32v(buffer, num_hints_offset, num_hints);
        }
        func_index = func_index.wrapping_add(1);
    }
    ZoneBuffer::patch_u32v(buffer, num_functions_offset, num_functions);
    ZoneBuffer::patch_u32v(
        buffer,
        section_size_offset,
        ZoneBuffer::offset(buffer).wrapping_sub(section_body_begin) as u32,
    );
}

pub unsafe fn WriteCompilationHintsToFile(buffer: *mut ZoneBuffer, native_module: *mut NativeModule) {
    // Write compilation hints to file.
    let hash = GetWireBytesHash(NativeModule::wire_bytes(native_module)) as u32;
    rt::local!(filename, __Cr_array_b7f31<i8, 48>);
    SNPrintF(
        __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<48>(filename),
        c"compilation-hints-wasm-%08x.wasm-no-header".as_ptr(),
        rt::va!(hash),
    );
    let mut data = rt::room!(UniqueArray<u8, *mut u8>);
    UniqueCopyOf_ZoneBuffer(&raw mut data, buffer);
    let _data = rt::guard(&raw mut data);
    let file = OS::FOpen(__Cr_array_b7f31::<i8, 48>::data(filename), c"wb".as_ptr());
    if !file.is_null() {
        PrintF(
            c"Emitting compilation hints to file '%s'\n".as_ptr(),
            rt::va!(__Cr_array_b7f31::<i8, 48>::data(filename)),
        );
        let written = fwrite(
            UniqueArray::<u8, *mut u8>::begin(&raw const data) as *const rt::c_void,
            1,
            UniqueArray::<u8, *mut u8>::size(&raw const data),
            file,
        );
        let _cmp = CmpEQImpl_usize_usize(written, UniqueArray::<u8, *mut u8>::size(&raw const data));
        rt::check!(_cmp, V8_Fatal, c"written == data.size()");
        Fclose(file);
    }
}
