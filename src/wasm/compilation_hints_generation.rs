// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/compilation-hints-generation.cc

use crate::imports::{fwrite, log2_with_f64};
use crate::lib::array::array;
use crate::lib::span::span;
use crate::lib::string_view::string_view;
use crate::lib::unordered_map::eq;
use crate::src::base::logging::{check_3, check_eq};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::wrappers::fclose;
use crate::src::base::strings::snprintf;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_zone_buffer};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::utils::printf;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::{
    CALL_TARGETS_STRING, COMPILATION_PRIORITY_STRING, INSTRUCTION_FREQUENCIES_STRING, UNKNOWN_SECTION_CODE,
};
use crate::src::wasm::wasm_module::{FunctionTypeFeedback, get_wire_bytes_hash};
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn emit_compilation_hints_to_buffer(buffer: Ptr<ZoneBuffer>, native_module: Ptr<NativeModule>) {
    let module = native_module.module();
    let _compilation_hints_mutex_guard = rt::scoped(MutexGuard::new(module.compilation_hints_mutex.p()));
    let _type_feedback_mutex_guard = rt::scoped(MutexGuard::new(module.type_feedback.mutex.p()));
    // Do not emit the wasm-module prelude for now.
    // buffer.write_u32(WASM_MAGIC);
    // buffer.write_u32(WASM_VERSION);

    // Emit the compilation-priority section.
    buffer.write_u8(UNKNOWN_SECTION_CODE as u8);
    let section_size_offset = buffer.reserve_u32v();
    let section_body_begin = (*buffer).offset();
    buffer.write_string(string_view::from_value(COMPILATION_PRIORITY_STRING.p().cast()));
    let mut num_functions: u32 = 0;
    let num_functions_offset = buffer.reserve_u32v();
    let mut func_index = module.num_imported_functions;
    while (func_index as usize) < module.functions.size() {
        {
            rt::object!(code_ref_scope = WasmCodeRefScope::construct());
            let code = native_module.get_code(func_index);
            if !code.is_null() {
                if !code.is_liftoff() {
                    printf(c"You're holding it wrong! Don't call %%GenerateWasmCompilationHints after triggering tier-up!\n".p(), rt::va!());
                    // Adapted version of "CrashUnlessFuzzing".
                    check_3!(V8_FLAGS.fuzzing, c"v8_flags.fuzzing");
                    return;
                }
                // The function was compiled; emit a compilation-priority hint.
                num_functions = num_functions.wrapping_add(1);
                buffer.write_u32v(func_index);
                buffer.write_u8(0); // Offset 0 for function-level hint.
                if module.marked_for_tierup.contains(func_index.p()) {
                    // Function was marked for optimization; also emit optimization
                    // priority.
                    buffer.write_u8(2); // Hint size.
                    buffer.write_u32v(0); // Compilation priority.
                    buffer.write_u32v(0); // Optimization priority.
                } else {
                    buffer.write_u8(1); // Hint size.
                    buffer.write_u32v(0); // Compilation priority.
                }
            }
        }
        func_index = func_index.wrapping_add(1);
    }
    buffer.patch_u32v(num_functions_offset, num_functions);
    buffer.patch_u32v(section_size_offset, (*buffer).offset().wrapping_sub(section_body_begin) as u32);
    // Emit the instruction-frequency section.
    buffer.write_u8(UNKNOWN_SECTION_CODE as u8);
    let section_size_offset = buffer.reserve_u32v();
    let section_body_begin = (*buffer).offset();
    buffer.write_string(string_view::from_value(INSTRUCTION_FREQUENCIES_STRING.p().cast()));
    let mut num_functions: u32 = 0;
    let num_functions_offset = buffer.reserve_u32v();
    let feedback = module.type_feedback.feedback_for_function.p();
    let mut func_index = module.num_imported_functions;
    while (func_index as usize) < module.functions.size() {
        'next: {
            let it = feedback.find_mut_3(func_index.p());
            if eq(it, feedback.end_mut()) {
                // No feedback.
                break 'next;
            }
            num_functions = num_functions.wrapping_add(1);
            buffer.write_u32v(func_index);
            let feedback_for_function = it.second.p();
            buffer.write_u32v(feedback_for_function.feedback_vector.size() as u32);
            let mut slot_index: usize = 0;
            while slot_index < feedback_for_function.feedback_vector.size() {
                let slot = feedback_for_function.feedback_vector.index_2(slot_index);
                let mut total_count_at_slot: i32 = 0;
                for call in 0..slot.num_cases() {
                    total_count_at_slot = total_count_at_slot.wrapping_add(slot.call_count(call));
                }
                let offset =
                    *module.feedback_slots_to_wire_byte_offsets.index_copy(func_index.p()).index_mut(slot_index);
                let relative_call_count = total_count_at_slot as f64 / feedback_for_function.num_invocations as f64;
                let log_relative_call_count: u8 =
                    rt::f64_to_u8(log2_with_f64(relative_call_count) + 32.0).min(64).max(1);
                buffer.write_u32v(offset);
                buffer.write_u32v(1); // Hint length.
                buffer.write_u8(log_relative_call_count);
                slot_index += 1;
            }
            buffer.patch_u32v(section_size_offset, (*buffer).offset().wrapping_sub(section_body_begin) as u32);
            buffer.patch_u32v(num_functions_offset, num_functions);
        }
        func_index = func_index.wrapping_add(1);
    }
    // Emit the call-targets section.
    buffer.write_u8(UNKNOWN_SECTION_CODE as u8);
    let section_size_offset = buffer.reserve_u32v();
    let section_body_begin = (*buffer).offset();
    buffer.write_string(string_view::from_value(CALL_TARGETS_STRING.p().cast()));
    let mut num_functions: u32 = 0;
    let num_functions_offset = buffer.reserve_u32v();
    let feedback = module.type_feedback.feedback_for_function.p();
    let mut func_index = module.num_imported_functions;
    while (func_index as usize) < module.functions.size() {
        'next: {
            let it = feedback.find_mut_3(func_index.p());
            if eq(it, feedback.end_mut()) {
                // No feedback.
                break 'next;
            }
            num_functions = num_functions.wrapping_add(1);
            buffer.write_u32v(func_index);
            let feedback_for_function = it.second.p();
            let mut num_hints: u32 = 0;
            let num_hints_offset = buffer.reserve_u32v();
            let mut slot_index: usize = 0;
            while slot_index < feedback_for_function.feedback_vector.size() {
                'next2: {
                    if *feedback_for_function.call_targets.index(slot_index) != FunctionTypeFeedback::CALL_INDIRECT
                        && *feedback_for_function.call_targets.index(slot_index) != FunctionTypeFeedback::CALL_REF
                    {
                        // Direct call, do not emit call targets.
                        break 'next2;
                    }
                    let slot = feedback_for_function.feedback_vector.index_2(slot_index);
                    if slot.num_cases() == 0 {
                        break 'next2;
                    }
                    num_hints = num_hints.wrapping_add(1);
                    let mut total_count_at_slot: i32 = 0;
                    for call in 0..slot.num_cases() {
                        total_count_at_slot = total_count_at_slot.wrapping_add(slot.call_count(call));
                    }
                    let offset =
                        *module.feedback_slots_to_wire_byte_offsets.index_copy(func_index.p()).index_mut(slot_index);
                    buffer.write_u32v(offset);
                    let hint_size_offset = buffer.reserve_u32v();
                    let hint_offset = (*buffer).offset();
                    let mut call: i32 = 0;
                    while call < slot.num_cases() {
                        buffer.write_u32v(slot.function_index(call) as u32);
                        buffer.write_u32v(rt::f64_to_u32(rt::math::floor(
                            slot.call_count(call) as f64 * 1e02 / total_count_at_slot as f64,
                        )));
                        call += 1;
                    }
                    buffer.patch_u32v(hint_size_offset, (*buffer).offset().wrapping_sub(hint_offset) as u32);
                }
                slot_index += 1;
            }
            buffer.patch_u32v(num_hints_offset, num_hints);
        }
        func_index = func_index.wrapping_add(1);
    }
    buffer.patch_u32v(num_functions_offset, num_functions);
    buffer.patch_u32v(section_size_offset, (*buffer).offset().wrapping_sub(section_body_begin) as u32);
}

pub unsafe fn write_compilation_hints_to_file(buffer: Ptr<ZoneBuffer>, native_module: Ptr<NativeModule>) {
    // Write compilation hints to file.
    let hash = get_wire_bytes_hash(native_module.wire_bytes()) as u32;
    rt::local!(filename, array<i8, 48>);
    snprintf(span::from_array_mut(filename), c"compilation-hints-wasm-%08x.wasm-no-header".p(), rt::va!(hash));
    rt::object!(UniqueArray<u8>, mut data = unique_copy_of_zone_buffer(buffer));
    let file = OS::f_open(filename.data_mut(), c"wb".p());
    if !file.is_null() {
        printf(c"Emitting compilation hints to file '%s'\n".p(), rt::va!(filename.data_mut()));
        let written = fwrite(data.begin().raw() as *const rt::c_void, 1, data.size(), file.raw());
        check_eq!(written, data.size(), c"written == data.size()");
        fclose(file);
    }
}
