// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/compilation-hints-generation.cc

use crate::imports::{fwrite, log2_with_x};
use crate::lib::array::array;
use crate::lib::span::span;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_map::{UnorderedMapFunctionTypeFeedback, UnorderedMapU32Vector, eq};
use crate::lib::unordered_set::UnorderedSetU32;
use crate::lib::vector::{VectorU32Allocator, VectorWasmFunction};
use crate::src::base::logging::{check_3, check_eq_3};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::wrappers::fclose;
use crate::src::base::strings::sn_print_f;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_2};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::utils::print_f;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::{
    CALL_TARGETS_STRING, COMPILATION_PRIORITY_STRING, INSTRUCTION_FREQUENCIES_STRING, UNKNOWN_SECTION_CODE,
};
use crate::src::wasm::wasm_module::{CallSiteFeedback, FunctionTypeFeedback, WasmModule, get_wire_bytes_hash};
use crate::src::wasm::wasm_module_builder::ZoneBuffer;

pub unsafe fn emit_compilation_hints_to_buffer(buffer: *mut ZoneBuffer, native_module: *mut NativeModule) {
    let module = NativeModule::module(native_module);
    let _compilation_hints_mutex_guard =
        rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(module as *mut WasmModule)).compilation_hints_mutex));
    let _type_feedback_mutex_guard =
        rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(module as *mut WasmModule)).type_feedback.mutex));
    // Do not emit the wasm-module prelude for now.
    // buffer.write_u32(WASM_MAGIC);
    // buffer.write_u32(WASM_VERSION);

    // Emit the compilation-priority section.
    ZoneBuffer::write_u8(buffer, UNKNOWN_SECTION_CODE as u8);
    let section_size_offset = ZoneBuffer::reserve_u32v(buffer);
    let section_body_begin = ZoneBuffer::offset(buffer);
    ZoneBuffer::write_string(
        buffer,
        basic_string_view::<i8, CharTraitsI8>::from_s(COMPILATION_PRIORITY_STRING.p() as *const i8),
    );
    let mut num_functions: u32 = 0;
    let num_functions_offset = ZoneBuffer::reserve_u32v(buffer);
    let mut func_index = (*module).num_imported_functions;
    while (func_index as usize) < VectorWasmFunction::size(&raw const (*module).functions) {
        {
            rt::object!(code_ref_scope = WasmCodeRefScope::construct());
            let code = NativeModule::get_code(native_module, func_index);
            if !code.is_null() {
                if !WasmCode::is_liftoff(code) {
                    print_f(c"You're holding it wrong! Don't call %%GenerateWasmCompilationHints after triggering tier-up!\n".as_ptr(), rt::va!());
                    // Adapted version of "CrashUnlessFuzzing".
                    check_3!((*V8_FLAGS.p()).fuzzing, c"v8_flags.fuzzing");
                    return;
                }
                // The function was compiled; emit a compilation-priority hint.
                num_functions = num_functions.wrapping_add(1);
                ZoneBuffer::write_u32v(buffer, func_index);
                ZoneBuffer::write_u8(buffer, 0); // Offset 0 for function-level hint.
                if UnorderedSetU32::contains(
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
    ZoneBuffer::write_u8(buffer, UNKNOWN_SECTION_CODE as u8);
    let section_size_offset = ZoneBuffer::reserve_u32v(buffer);
    let section_body_begin = ZoneBuffer::offset(buffer);
    ZoneBuffer::write_string(
        buffer,
        basic_string_view::<i8, CharTraitsI8>::from_s(INSTRUCTION_FREQUENCIES_STRING.p() as *const i8),
    );
    let mut num_functions: u32 = 0;
    let num_functions_offset = ZoneBuffer::reserve_u32v(buffer);
    let feedback = &raw mut (*(module as *mut WasmModule)).type_feedback.feedback_for_function;
    let mut func_index = (*module).num_imported_functions;
    while (func_index as usize) < VectorWasmFunction::size(&raw const (*module).functions) {
        'next: {
            let it = UnorderedMapFunctionTypeFeedback::find_u32(feedback, &raw const func_index);
            if eq::<u32, FunctionTypeFeedback>(it, UnorderedMapFunctionTypeFeedback::end(feedback)) {
                // No feedback.
                break 'next;
            }
            num_functions = num_functions.wrapping_add(1);
            ZoneBuffer::write_u32v(buffer, func_index);
            let feedback_for_function = &raw mut (*it.arrow()).second;
            ZoneBuffer::write_u32v(
                buffer,
                <UniqueArray<CallSiteFeedback>>::size(&raw const (*feedback_for_function).feedback_vector) as u32,
            );
            let mut slot_index: usize = 0;
            while slot_index
                < <UniqueArray<CallSiteFeedback>>::size(&raw const (*feedback_for_function).feedback_vector)
            {
                let slot = <UniqueArray<CallSiteFeedback>>::index_3(
                    &raw const (*feedback_for_function).feedback_vector,
                    slot_index,
                );
                let mut total_count_at_slot: i32 = 0;
                for call in 0..CallSiteFeedback::num_cases(slot) {
                    total_count_at_slot = total_count_at_slot.wrapping_add(CallSiteFeedback::call_count(slot, call));
                }
                let offset = *VectorU32Allocator::index(
                    UnorderedMapU32Vector::index(
                        &raw mut (*(module as *mut WasmModule)).feedback_slots_to_wire_byte_offsets,
                        &raw const func_index,
                    ),
                    slot_index,
                );
                let relative_call_count = total_count_at_slot as f64 / (*feedback_for_function).num_invocations as f64;
                let log_relative_call_count: u8 = rt::f64_to_u8(log2_with_x(relative_call_count) + 32.0).min(64).max(1);
                ZoneBuffer::write_u32v(buffer, offset);
                ZoneBuffer::write_u32v(buffer, 1); // Hint length.
                ZoneBuffer::write_u8(buffer, log_relative_call_count);
                slot_index += 1;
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
    ZoneBuffer::write_u8(buffer, UNKNOWN_SECTION_CODE as u8);
    let section_size_offset = ZoneBuffer::reserve_u32v(buffer);
    let section_body_begin = ZoneBuffer::offset(buffer);
    ZoneBuffer::write_string(
        buffer,
        basic_string_view::<i8, CharTraitsI8>::from_s(CALL_TARGETS_STRING.p() as *const i8),
    );
    let mut num_functions: u32 = 0;
    let num_functions_offset = ZoneBuffer::reserve_u32v(buffer);
    let feedback = &raw mut (*(module as *mut WasmModule)).type_feedback.feedback_for_function;
    let mut func_index = (*module).num_imported_functions;
    while (func_index as usize) < VectorWasmFunction::size(&raw const (*module).functions) {
        'next: {
            let it = UnorderedMapFunctionTypeFeedback::find_u32(feedback, &raw const func_index);
            if eq::<u32, FunctionTypeFeedback>(it, UnorderedMapFunctionTypeFeedback::end(feedback)) {
                // No feedback.
                break 'next;
            }
            num_functions = num_functions.wrapping_add(1);
            ZoneBuffer::write_u32v(buffer, func_index);
            let feedback_for_function = &raw mut (*it.arrow()).second;
            let mut num_hints: u32 = 0;
            let num_hints_offset = ZoneBuffer::reserve_u32v(buffer);
            let mut slot_index: usize = 0;
            while slot_index
                < <UniqueArray<CallSiteFeedback>>::size(&raw const (*feedback_for_function).feedback_vector)
            {
                'next2: {
                    if *<UniqueArray<u32>>::index(&raw const (*feedback_for_function).call_targets, slot_index)
                        != FunctionTypeFeedback::CALL_INDIRECT
                        && *<UniqueArray<u32>>::index(&raw const (*feedback_for_function).call_targets, slot_index)
                            != FunctionTypeFeedback::CALL_REF
                    {
                        // Direct call, do not emit call targets.
                        break 'next2;
                    }
                    let slot = <UniqueArray<CallSiteFeedback>>::index_3(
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
                    let offset = *VectorU32Allocator::index(
                        UnorderedMapU32Vector::index(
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
                        call += 1;
                    }
                    ZoneBuffer::patch_u32v(
                        buffer,
                        hint_size_offset,
                        ZoneBuffer::offset(buffer).wrapping_sub(hint_offset) as u32,
                    );
                }
                slot_index += 1;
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

pub unsafe fn write_compilation_hints_to_file(buffer: *mut ZoneBuffer, native_module: *mut NativeModule) {
    // Write compilation hints to file.
    let hash = get_wire_bytes_hash(NativeModule::wire_bytes(native_module)) as u32;
    rt::local!(filename, array<i8, 48>);
    sn_print_f(
        <span<i8>>::from_array::<array<i8, 48>, 48>(filename),
        c"compilation-hints-wasm-%08x.wasm-no-header".as_ptr(),
        rt::va!(hash),
    );
    let mut data = rt::room!(UniqueArray<u8>);
    unique_copy_of_2::<u8, *const ZoneBuffer, ZoneBuffer>(&raw mut data, buffer);
    let _data = rt::guard(&raw mut data);
    let file = OS::f_open(array::<i8, 48>::data(filename), c"wb".as_ptr());
    if !file.is_null() {
        print_f(c"Emitting compilation hints to file '%s'\n".as_ptr(), rt::va!(array::<i8, 48>::data(filename)));
        let written = fwrite(
            <UniqueArray<u8>>::begin(&raw const data) as *const rt::c_void,
            1,
            <UniqueArray<u8>>::size(&raw const data),
            file,
        );
        check_eq_3!(written, <UniqueArray<u8>>::size(&raw const data), c"written == data.size()");
        fclose(file);
    }
}
