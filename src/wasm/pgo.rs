// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/pgo.cc, src/wasm/pgo.h

use crate::imports::{ferror, fseek, ftell, fwrite, rewind};
use crate::lib::__algorithm::sort::sort___wrap_iter_u32_ptr;
use crate::lib::__atomic::atomic::{__atomic_base_u32_0, atomic_u32};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::span::span_i8;
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::src::base::logging::{CmpEQImpl_i32_i32, CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::wrappers::Fclose;
use crate::src::base::strings::SNPrintF;
use crate::src::base::unique_array::{
    UniqueArray_CallSiteFeedback, UniqueArray_u32, UniqueArray_u8, UniqueCopyOf_ZoneBuffer,
};
use crate::src::base::vector::{VectorOf_vector_u32_ref, Vector_const_u32, Vector_const_u8, Vector_u8};
use crate::src::copies::base::logging::{CmpEQImpl_1f9a, CmpEQImpl_const_u8_ptr_const_u8_ptr, CmpLEImpl_u32_u32};
use crate::src::copies::lib::__memory::unique_ptr::{make_unique_06ba, unique_ptr_ProfileInformation};
use crate::src::copies::lib::__utility::pair::{get_0_f8c5, get_1_2362, pair_const_u32_FunctionTypeFeedback};
use crate::src::copies::lib::__utility::swap::swap_UniqueArray_CallSiteFeedback;
use crate::src::copies::lib::__vector::vector::vector_u32;
use crate::src::copies::lib::array::array_i8_32;
use crate::src::copies::lib::unordered_map::{
    __hash_map_const_iterator_0c72, __hash_map_iterator_9441, op_eq___hash_map_const_iterator_0c72_ref,
    unordered_map_u32_FunctionTypeFeedback,
};
use crate::src::flags::flags::v8_flags;
use crate::src::utils::utils::PrintF;
use crate::src::wasm::decoder::Decoder;
use crate::src::wasm::wasm_module::{
    CallSiteFeedback, CallSiteFeedback_PolymorphicCase, FunctionTypeFeedback, GetWireBytesHash, WasmModule,
};
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;

pub const kFunctionExecutedBit: u8 = 1 << 0;

pub const kFunctionTieredUpBit: u8 = 1 << 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileGenerator {
    pub module_: *const WasmModule,
    pub allocator_: AccountingAllocator,
    pub zone_: Zone,
    pub type_feedback_mutex_guard_: MutexGuard,
    pub tiering_budget_array_: *const atomic_u32,
}

impl rt::Destroy for ProfileGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfileGenerator) { ProfileGenerator::dtor(this) }
}

impl ProfileGenerator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MutexGuard::dtor(&raw mut (*this).type_feedback_mutex_guard_);
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, module: *const WasmModule, tiering_budget_array: *const atomic_u32) {
        (*this).module_ = module;
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"wasm::ProfileGenerator".as_ptr());
        (*this).type_feedback_mutex_guard_ =
            MutexGuard::new(&raw mut (*(module as *mut WasmModule)).type_feedback.mutex);
        (*this).tiering_budget_array_ = tiering_budget_array;
    }

    #[inline]
    pub unsafe fn GetProfileData(ret: *mut UniqueArray_u8, this: *mut Self) {
        let mut buffer = ZoneBuffer::new(&raw mut (*this).zone_, ZoneBuffer::kInitialSize);
        Self::SerializeTypeFeedback(this, &raw mut buffer);
        Self::SerializeTieringInfo(this, &raw mut buffer);
        UniqueCopyOf_ZoneBuffer(ret, &raw const buffer);
    }

    #[inline]
    pub unsafe fn SerializeTypeFeedback(this: *mut Self, buffer: *mut ZoneBuffer) {
        let feedback_for_function: *const unordered_map_u32_FunctionTypeFeedback =
            &raw const (*((*this).module_ as *mut WasmModule)).type_feedback.feedback_for_function;
        // Get an ordered list of function indexes, so we generate deterministic
        // data.
        let mut ordered_function_indexes = vector_u32::new();
        let _ordered_function_indexes = rt::guard(&raw mut ordered_function_indexes);
        vector_u32::reserve(
            &raw mut ordered_function_indexes,
            unordered_map_u32_FunctionTypeFeedback::size(feedback_for_function),
        );
        let mut begin_1 = unordered_map_u32_FunctionTypeFeedback::begin(feedback_for_function);
        let end_1 = unordered_map_u32_FunctionTypeFeedback::end_const(feedback_for_function);
        while !op_eq___hash_map_const_iterator_0c72_ref(begin_1, end_1) {
            'next: {
                let entry: *const pair_const_u32_FunctionTypeFeedback = begin_1.op_deref();
                // Skip functions for which we have no feedback.
                if UniqueArray_CallSiteFeedback::empty(&raw const (*entry).second.feedback_vector) {
                    break 'next;
                }
                vector_u32::__Cr_push_back_u32_ref_333f9(&raw mut ordered_function_indexes, &raw const (*entry).first);
            }
            __hash_map_const_iterator_0c72::op_inc(&raw mut begin_1);
        }
        sort___wrap_iter_u32_ptr(
            vector_u32::begin(&raw mut ordered_function_indexes),
            vector_u32::end(&raw mut ordered_function_indexes),
        );
        ZoneBuffer::write_u32v(buffer, vector_u32::size(&raw const ordered_function_indexes) as u32);
        for func_index in rt::values(
            vector_u32::begin(&raw mut ordered_function_indexes).__i_,
            vector_u32::end(&raw mut ordered_function_indexes).__i_,
        ) {
            ZoneBuffer::write_u32v(buffer, func_index);
            // Serialize {feedback_vector}.
            let feedback: *const FunctionTypeFeedback =
                unordered_map_u32_FunctionTypeFeedback::at(feedback_for_function, &raw const func_index);
            ZoneBuffer::write_u32v(
                buffer,
                UniqueArray_CallSiteFeedback::size(&raw const (*feedback).feedback_vector) as u32,
            );
            for call_site_feedback in rt::each(
                UniqueArray_CallSiteFeedback::begin(&raw const (*feedback).feedback_vector),
                UniqueArray_CallSiteFeedback::end(&raw const (*feedback).feedback_vector),
            ) {
                let cases = CallSiteFeedback::num_cases(call_site_feedback);
                ZoneBuffer::write_i32v(buffer, cases);
                for i in 0..cases {
                    ZoneBuffer::write_i32v(buffer, CallSiteFeedback::function_index(call_site_feedback, i));
                    ZoneBuffer::write_i32v(buffer, CallSiteFeedback::call_count(call_site_feedback, i));
                }
            }
            // Serialize {call_targets}.
            ZoneBuffer::write_u32v(buffer, UniqueArray_u32::size(&raw const (*feedback).call_targets) as u32);
            for call_target in rt::values(
                UniqueArray_u32::begin(&raw const (*feedback).call_targets),
                UniqueArray_u32::end(&raw const (*feedback).call_targets),
            ) {
                ZoneBuffer::write_u32v(buffer, call_target);
            }
        }
    }

    #[inline]
    pub unsafe fn SerializeTieringInfo(this: *mut Self, buffer: *mut ZoneBuffer) {
        let feedback_for_function: *const unordered_map_u32_FunctionTypeFeedback =
            &raw const (*((*this).module_ as *mut WasmModule)).type_feedback.feedback_for_function;
        let initial_budget = (*v8_flags.p()).wasm_tiering_budget.to_i32() as u32;
        let mut declared_index: u32 = 0;
        while declared_index < (*(*this).module_).num_declared_functions {
            let func_index: u32 = declared_index.wrapping_add((*(*this).module_).num_imported_functions);
            let feedback_it =
                unordered_map_u32_FunctionTypeFeedback::find_const(feedback_for_function, &raw const func_index);
            let prio: i32 = if op_eq___hash_map_const_iterator_0c72_ref(
                feedback_it,
                unordered_map_u32_FunctionTypeFeedback::end_const(feedback_for_function),
            ) {
                0
            } else {
                (*feedback_it.op_arrow()).second.tierup_priority
            };
            let remaining_budget = __atomic_base_u32_0::load(
                &raw const (*(*this).tiering_budget_array_.offset(declared_index as isize)).base.base,
                memory_order_relaxed,
            );
            let was_tiered_up: bool = prio > 0;
            let was_executed: bool = was_tiered_up || remaining_budget != initial_budget;
            // TODO(13209): Make this less V8-specific for productionization.
            ZoneBuffer::write_u8(
                buffer,
                (if was_executed { kFunctionExecutedBit as i32 } else { 0i32 }
                    | if was_tiered_up { kFunctionTieredUpBit as i32 } else { 0 }) as u8,
            );
            declared_index = declared_index.wrapping_add(1);
        }
    }
}

pub unsafe fn DeserializeTypeFeedback(decoder: *mut Decoder, module: *const WasmModule) {
    let _mutex_guard = rt::scoped(MutexGuard::new(&raw mut (*(module as *mut WasmModule)).type_feedback.mutex));
    let feedback_for_function: *mut unordered_map_u32_FunctionTypeFeedback =
        &raw mut (*(module as *mut WasmModule)).type_feedback.feedback_for_function;
    let num_entries = Decoder::consume_u32v(decoder, c"num function entries".as_ptr());
    let _cmp = CmpLEImpl_u32_u32(num_entries, (*module).num_declared_functions);
    rt::check!(_cmp, V8_Fatal, c"num_entries <= module->num_declared_functions");
    let mut missing_entries = num_entries;
    while missing_entries > 0 {
        {
            let mut function_feedback = FunctionTypeFeedback::new();
            let _function_feedback = rt::guard(&raw mut function_feedback);
            let mut function_index = Decoder::consume_u32v(decoder, c"function index".as_ptr());
            // Deserialize {feedback_vector}.
            let feedback_vector_size = Decoder::consume_u32v(decoder, c"feedback vector size".as_ptr());
            {
                rt::temp!(t_1, UniqueArray_CallSiteFeedback);
                UniqueArray_CallSiteFeedback::NewForOverwrite(t_1.p(), feedback_vector_size as usize);
                UniqueArray_CallSiteFeedback::op_assign_CallSiteFeedback(
                    &raw mut function_feedback.feedback_vector,
                    t_1.live(),
                )
            };
            for feedback in rt::each(
                UniqueArray_CallSiteFeedback::begin(&raw const function_feedback.feedback_vector),
                UniqueArray_CallSiteFeedback::end(&raw const function_feedback.feedback_vector),
            ) {
                let num_cases = Decoder::consume_i32v(decoder, c"num cases".as_ptr());
                if num_cases == 0 {
                    continue;
                }
                if num_cases == 1 {
                    let called_function_index = Decoder::consume_i32v(decoder, c"function index".as_ptr());
                    let call_count = Decoder::consume_i32v(decoder, c"call count".as_ptr());
                    CallSiteFeedback::wasm_op_assign_CallSiteFeedback_ref_0ab5a(
                        feedback,
                        &mut rt::scoped(CallSiteFeedback::new_i32(called_function_index, call_count)).0,
                    );
                } else {
                    let polymorphic =
                        rt::operator_new(rt::array_size::<CallSiteFeedback_PolymorphicCase>(num_cases as usize, 0))
                            as *mut CallSiteFeedback_PolymorphicCase;
                    for i in 0..num_cases {
                        (*polymorphic.offset(i as isize)).function_index =
                            Decoder::consume_i32v(decoder, c"function index".as_ptr());
                        (*polymorphic.offset(i as isize)).absolute_call_frequency =
                            Decoder::consume_i32v(decoder, c"call count".as_ptr());
                    }
                    CallSiteFeedback::wasm_op_assign_CallSiteFeedback_ref_0ab5a(
                        feedback,
                        &mut rt::scoped(CallSiteFeedback::new_PolymorphicCase_ptr(polymorphic, num_cases)).0,
                    );
                }
            }
            // Deserialize {call_targets}.
            let num_call_targets = Decoder::consume_u32v(decoder, c"num call targets".as_ptr());
            {
                rt::temp!(t_4, UniqueArray_u32);
                UniqueArray_u32::NewForOverwrite(t_4.p(), num_call_targets as usize);
                UniqueArray_u32::op_assign_u32(&raw mut function_feedback.call_targets, t_4.live())
            };
            for call_target in rt::each(
                UniqueArray_u32::begin(&raw const function_feedback.call_targets),
                UniqueArray_u32::end(&raw const function_feedback.call_targets),
            ) {
                *call_target = Decoder::consume_u32v(decoder, c"call target".as_ptr());
            }
            // Finally, insert the new feedback into the map. Overwrite existing
            // feedback, but check for consistency.
            let mut parts = unordered_map_u32_FunctionTypeFeedback::emplace_u32_ref_FunctionTypeFeedback(
                feedback_for_function,
                &raw mut function_index,
                &raw mut function_feedback,
            );
            let feedback_it: *mut __hash_map_iterator_9441 = get_0_f8c5(&raw mut parts);
            let is_new: *mut bool = get_1_2362(&raw mut parts);
            if !*is_new {
                let old_feedback: *mut FunctionTypeFeedback = &raw mut (*(*feedback_it).op_arrow()).second;
                rt::check!(UniqueArray_CallSiteFeedback::empty(&raw const (*old_feedback).feedback_vector) || UniqueArray_CallSiteFeedback::size(&raw const (*old_feedback).feedback_vector) == feedback_vector_size as usize, V8_Fatal, c"old_feedback.feedback_vector.empty() || old_feedback.feedback_vector.size() == feedback_vector_size");
                let _cmp =
                    CmpEQImpl_1f9a(&raw const (*old_feedback).call_targets, &raw const function_feedback.call_targets);
                rt::check!(_cmp, V8_Fatal, c"old_feedback.call_targets == function_feedback.call_targets");
                swap_UniqueArray_CallSiteFeedback(
                    &raw mut (*old_feedback).feedback_vector,
                    &raw mut function_feedback.feedback_vector,
                );
            }
        }
        missing_entries = missing_entries.wrapping_sub(1);
    }
}

pub unsafe fn DeserializeTieringInformation(
    decoder: *mut Decoder,
    module: *const WasmModule,
) -> unique_ptr_ProfileInformation {
    let mut executed_functions = vector_u32::new();
    let _executed_functions = rt::guard(&raw mut executed_functions);
    let mut tiered_up_functions = vector_u32::new();
    let _tiered_up_functions = rt::guard(&raw mut tiered_up_functions);
    let start = (*module).num_imported_functions;
    let end: u32 = start.wrapping_add((*module).num_declared_functions);
    let mut func_index = start;
    while func_index < end {
        let tiering_info = Decoder::consume_u8(decoder, c"tiering info".as_ptr());
        let _cmp = CmpEQImpl_i32_i32(0, tiering_info as i32 & !3);
        rt::check!(_cmp, V8_Fatal, c"0 == tiering_info & ~3");
        let was_executed: bool = (tiering_info & kFunctionExecutedBit) != 0;
        let was_tiered_up: bool = (tiering_info & kFunctionTieredUpBit) != 0;
        if was_tiered_up {
            vector_u32::__Cr_push_back_u32_ref_333f9(&raw mut tiered_up_functions, &raw const func_index);
        }
        if was_executed {
            vector_u32::__Cr_push_back_u32_ref_333f9(&raw mut executed_functions, &raw const func_index);
        }
        func_index = func_index.wrapping_add(1);
    }
    make_unique_06ba(&raw mut executed_functions, &raw mut tiered_up_functions)
}

pub unsafe fn RestoreProfileData(module: *const WasmModule, profile_data: Vector_u8) -> unique_ptr_ProfileInformation {
    let mut decoder = rt::room!(Decoder);
    Decoder::ctor_u8_ptr_u8_ptr_u32(&raw mut decoder, profile_data.begin(), profile_data.end(), 0);
    let _decoder = rt::guard(&raw mut decoder);
    DeserializeTypeFeedback(&raw mut decoder, module);
    let mut pgo_info = DeserializeTieringInformation(&raw mut decoder, module);
    let _pgo_info = rt::guard(&raw mut pgo_info);
    rt::check!(Decoder::ok(&raw const decoder), V8_Fatal, c"decoder.ok()");
    let _cmp = CmpEQImpl_const_u8_ptr_const_u8_ptr(Decoder::pc(&raw const decoder), Decoder::end(&raw const decoder));
    rt::check!(_cmp, V8_Fatal, c"decoder.pc() == decoder.end()");
    _pgo_info.forget();
    pgo_info
}

pub unsafe fn DumpProfileToFile(
    module: *const WasmModule,
    wire_bytes: Vector_const_u8,
    tiering_budget_array: *mut atomic_u32,
) {
    rt::check!(!wire_bytes.empty(), V8_Fatal, c"!wire_bytes.empty()");
    // File are named `profile-wasm-<hash>`.
    // We use the same hash as for reported scripts, to make it easier to
    // correlate files to wasm modules (see {CreateWasmScript}).
    let hash = GetWireBytesHash(wire_bytes) as u32;
    rt::large!(filename, array_i8_32);
    SNPrintF(span_i8::new_i8_32(filename), c"profile-wasm-%08x".as_ptr(), rt::va!(hash));
    let mut profile_generator = rt::room!(ProfileGenerator);
    ProfileGenerator::ctor(&raw mut profile_generator, module, tiering_budget_array);
    let _profile_generator = rt::guard(&raw mut profile_generator);
    let mut profile_data = rt::room!(UniqueArray_u8);
    ProfileGenerator::GetProfileData(&raw mut profile_data, &raw mut profile_generator);
    let _profile_data = rt::guard(&raw mut profile_data);
    PrintF(
        c"Dumping Wasm PGO data to file '%s' (module size %zu, %u declared functions, %zu bytes PGO data)\n".as_ptr(),
        rt::va!(
            array_i8_32::data(filename),
            wire_bytes.size(),
            (*module).num_declared_functions,
            UniqueArray_u8::size(&raw const profile_data)
        ),
    );
    let file = OS::FOpen(array_i8_32::data(filename), c"wb".as_ptr());
    if !file.is_null() {
        let written = fwrite(
            UniqueArray_u8::begin(&raw const profile_data) as *const rt::c_void,
            1,
            UniqueArray_u8::size(&raw const profile_data),
            file,
        );
        let _cmp = CmpEQImpl_usize_usize(UniqueArray_u8::size(&raw const profile_data), written);
        rt::check!(_cmp, V8_Fatal, c"profile_data.size() == written");
        Fclose(file);
    }
}

pub unsafe fn LoadProfileFromFile(
    module: *const WasmModule,
    wire_bytes: Vector_const_u8,
) -> unique_ptr_ProfileInformation {
    rt::check!(!wire_bytes.empty(), V8_Fatal, c"!wire_bytes.empty()");
    // File are named `profile-wasm-<hash>`.
    // We use the same hash as for reported scripts, to make it easier to
    // correlate files to wasm modules (see {CreateWasmScript}).
    let hash = GetWireBytesHash(wire_bytes) as u32;
    rt::large!(filename, array_i8_32);
    SNPrintF(span_i8::new_i8_32(filename), c"profile-wasm-%08x".as_ptr(), rt::va!(hash));
    let file = OS::FOpen(array_i8_32::data(filename), c"rb".as_ptr());
    if file.is_null() {
        PrintF(c"No Wasm PGO data found: Cannot open file '%s'\n".as_ptr(), rt::va!(array_i8_32::data(filename)));
        return unique_ptr_ProfileInformation::new_0739();
    }
    fseek(file, 0, 2);
    let size = ftell(file) as usize;
    rewind(file);
    PrintF(c"Loading Wasm PGO data from file '%s' (%zu bytes)\n".as_ptr(), rt::va!(array_i8_32::data(filename), size));
    let mut profile_data = rt::room!(UniqueArray_u8);
    UniqueArray_u8::NewForOverwrite(&raw mut profile_data, size);
    let _profile_data = rt::guard(&raw mut profile_data);
    let mut read: usize = 0;
    while read < size {
        read = read.wrapping_add(fread(
            UniqueArray_u8::begin(&raw const profile_data).add(read) as *mut rt::c_void,
            1,
            size.wrapping_sub(read),
            file,
        ));
        rt::check!(ferror(file) == 0, V8_Fatal, c"!ferror(file)");
    }
    Fclose(file);
    RestoreProfileData(module, Vector_u8::new_u8_18446744073709551615(UniqueArray_u8::as_span(&raw const profile_data)))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileInformation {
    pub executed_functions_: vector_u32,
    pub tiered_up_functions_: vector_u32,
}

impl ProfileInformation {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_u32::dtor(&raw mut (*this).tiered_up_functions_);
        vector_u32::dtor(&raw mut (*this).executed_functions_);
    }

    #[inline]
    pub unsafe fn new(executed_functions: *mut vector_u32, tiered_up_functions: *mut vector_u32) -> Self {
        Self {
            executed_functions_: vector_u32::new_vector_u32_ref(executed_functions),
            tiered_up_functions_: vector_u32::new_vector_u32_ref(tiered_up_functions),
        }
    }

    #[inline]
    pub unsafe fn executed_functions(this: *const Self) -> Vector_const_u32 {
        VectorOf_vector_u32_ref(&raw const (*this).executed_functions_)
    }

    #[inline]
    pub unsafe fn tiered_up_functions(this: *const Self) -> Vector_const_u32 {
        VectorOf_vector_u32_ref(&raw const (*this).tiered_up_functions_)
    }
}
