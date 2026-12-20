// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/pgo.cc, src/wasm/pgo.h

use crate::imports::{ferror, fseek, ftell, fwrite, rewind};
use crate::include::v8_maybe::Destroy;
use crate::lib::algorithm::sort_wrap_iter;
use crate::lib::array::array;
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::hash_table::{HashNodeFunctionTypeFeedback, __hash_const_iterator};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::span::span;
use crate::lib::unordered_map::{UnorderedMapFunctionTypeFeedback, __hash_map_const_iterator, eq_hash_const_iterator};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::src::base::logging::{check, check_eq, check_eq_3, check_le_3, cmp_eq_impl_11, cmp_eq_impl_9, v8_fatal};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::wrappers::fclose;
use crate::src::base::strings::sn_print_f;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_2};
use crate::src::base::vector::{ConstVector, Vector, vector_of_2};
use crate::src::copies::lib::memory::make_unique_profile_information;
use crate::src::copies::lib::utility::swap_mut_call_site_feedback;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::utils::print_f;
use crate::src::wasm::decoder::Decoder;
use crate::src::wasm::wasm_module::{
    CallSiteFeedback, FunctionTypeFeedback, PolymorphicCase, WasmModule, get_wire_bytes_hash,
};
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileInformation {
    pub executed_functions: vector<u32, allocator<u32>>,
    pub tiered_up_functions: vector<u32, allocator<u32>>,
}

impl ProfileInformation {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).tiered_up_functions);
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).executed_functions);
    }
}

rt::forward!(ProfileInformation as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl ProfileInformation {
    #[inline]
    pub unsafe fn new(
        executed_functions: *mut vector<u32, allocator<u32>>,
        tiered_up_functions: *mut vector<u32, allocator<u32>>,
    ) -> Self {
        Self {
            executed_functions: vector::<u32, allocator<u32>>::new_move(executed_functions),
            tiered_up_functions: vector::<u32, allocator<u32>>::new_move(tiered_up_functions),
        }
    }

    #[inline]
    pub unsafe fn executed_functions(this: *const Self) -> ConstVector<u32> {
        vector_of_2::<*const vector<u32, allocator<u32>>, ConstVector<u32>, *const u32, vector<u32, allocator<u32>>>(
            &raw const (*this).executed_functions,
        )
    }

    #[inline]
    pub unsafe fn tiered_up_functions(this: *const Self) -> ConstVector<u32> {
        vector_of_2::<*const vector<u32, allocator<u32>>, ConstVector<u32>, *const u32, vector<u32, allocator<u32>>>(
            &raw const (*this).tiered_up_functions,
        )
    }
}

pub const FUNCTION_EXECUTED_BIT: u8 = 1 << 0;

pub const FUNCTION_TIERED_UP_BIT: u8 = 1 << 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileGenerator {
    pub module: *const WasmModule,
    pub allocator: AccountingAllocator,
    pub zone: Zone,
    pub type_feedback_mutex_guard: MutexGuard,
    pub tiering_budget_array: *const atomic<u32, AtomicBaseTrue<u32>>,
}

impl ProfileGenerator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MutexGuard::destroy(&raw mut (*this).type_feedback_mutex_guard);
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        module: *const WasmModule,
        tiering_budget_array: *const atomic<u32, AtomicBaseTrue<u32>>,
    ) {
        (*this).module = module;
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"wasm::ProfileGenerator".as_ptr());
        (*this).type_feedback_mutex_guard =
            MutexGuard::new(&raw mut (*(module as *mut WasmModule)).type_feedback.mutex);
        (*this).tiering_budget_array = tiering_budget_array;
    }

    #[inline]
    pub unsafe fn get_profile_data(ret: *mut UniqueArray<u8>, this: *mut Self) {
        let mut buffer = ZoneBuffer::new(&raw mut (*this).zone, ZoneBuffer::INITIAL_SIZE);
        Self::serialize_type_feedback(this, &raw mut buffer);
        Self::serialize_tiering_info(this, &raw mut buffer);
        unique_copy_of_2::<u8, *const ZoneBuffer, ZoneBuffer>(ret, &raw const buffer);
    }

    #[inline]
    pub unsafe fn serialize_type_feedback(this: *mut Self, buffer: *mut ZoneBuffer) {
        let feedback_for_function =
            &raw const (*((*this).module as *mut WasmModule)).type_feedback.feedback_for_function;
        // Get an ordered list of function indexes, so we generate deterministic
        // data.
        rt::scoped!(vector<u32, allocator<u32>>, ordered_function_indexes = vector::<u32, allocator<u32>>::new());
        vector::<u32, allocator<u32>>::reserve(
            &raw mut ordered_function_indexes,
            UnorderedMapFunctionTypeFeedback::size(feedback_for_function),
        );
        let mut begin = UnorderedMapFunctionTypeFeedback::begin(feedback_for_function);
        let end = UnorderedMapFunctionTypeFeedback::end(feedback_for_function);
        while !eq_hash_const_iterator::<u32, FunctionTypeFeedback>(begin, end) {
            'next: {
                let entry = begin.deref();
                // Skip functions for which we have no feedback.
                if <UniqueArray<CallSiteFeedback>>::empty(&raw const (*entry).second.feedback_vector) {
                    break 'next;
                }
                vector::<u32, allocator<u32>>::push_back_copy(&raw mut ordered_function_indexes, (*entry).first);
            }
            __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeFunctionTypeFeedback>>::inc(&raw mut begin);
        }
        sort_wrap_iter::<u32>(
            vector::<u32, allocator<u32>>::begin_mut(&raw mut ordered_function_indexes),
            vector::<u32, allocator<u32>>::end_mut(&raw mut ordered_function_indexes),
        );
        ZoneBuffer::write_u32v(buffer, vector::<u32, allocator<u32>>::size(&raw const ordered_function_indexes) as u32);
        for func_index in rt::values(
            vector::<u32, allocator<u32>>::begin_mut(&raw mut ordered_function_indexes).__i,
            vector::<u32, allocator<u32>>::end_mut(&raw mut ordered_function_indexes).__i,
        ) {
            ZoneBuffer::write_u32v(buffer, func_index);
            // Serialize {feedback_vector}.
            let feedback = UnorderedMapFunctionTypeFeedback::at_u32(feedback_for_function, &raw const func_index);
            ZoneBuffer::write_u32v(
                buffer,
                <UniqueArray<CallSiteFeedback>>::size(&raw const (*feedback).feedback_vector) as u32,
            );
            for call_site_feedback in rt::each(
                <UniqueArray<CallSiteFeedback>>::begin(&raw const (*feedback).feedback_vector),
                <UniqueArray<CallSiteFeedback>>::end(&raw const (*feedback).feedback_vector),
            ) {
                let cases = CallSiteFeedback::num_cases(call_site_feedback);
                ZoneBuffer::write_i32v(buffer, cases);
                for i in 0..cases {
                    ZoneBuffer::write_i32v(buffer, CallSiteFeedback::function_index(call_site_feedback, i));
                    ZoneBuffer::write_i32v(buffer, CallSiteFeedback::call_count(call_site_feedback, i));
                }
            }
            // Serialize {call_targets}.
            ZoneBuffer::write_u32v(buffer, <UniqueArray<u32>>::size(&raw const (*feedback).call_targets) as u32);
            for call_target in rt::values(
                <UniqueArray<u32>>::begin(&raw const (*feedback).call_targets),
                <UniqueArray<u32>>::end(&raw const (*feedback).call_targets),
            ) {
                ZoneBuffer::write_u32v(buffer, call_target);
            }
        }
    }

    #[inline]
    pub unsafe fn serialize_tiering_info(this: *mut Self, buffer: *mut ZoneBuffer) {
        let feedback_for_function =
            &raw const (*((*this).module as *mut WasmModule)).type_feedback.feedback_for_function;
        let initial_budget = V8_FLAGS.wasm_tiering_budget.to_i32() as u32;
        let mut declared_index: u32 = 0;
        while declared_index < (*(*this).module).num_declared_functions {
            let func_index = declared_index.wrapping_add((*(*this).module).num_imported_functions);
            let feedback_it = UnorderedMapFunctionTypeFeedback::find_u32(feedback_for_function, &raw const func_index);
            let prio: i32 = if eq_hash_const_iterator::<u32, FunctionTypeFeedback>(
                feedback_it,
                UnorderedMapFunctionTypeFeedback::end(feedback_for_function),
            ) {
                0
            } else {
                (*feedback_it.arrow()).second.tierup_priority
            };
            let remaining_budget = __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::load(
                &raw const (*(*this).tiering_budget_array.offset(declared_index as isize)).base.base,
                MEMORY_ORDER_RELAXED,
            );
            let was_tiered_up = prio > 0;
            let was_executed = was_tiered_up || remaining_budget != initial_budget;
            // TODO(13209): Make this less V8-specific for productionization.
            ZoneBuffer::write_u8(
                buffer,
                (if was_executed { FUNCTION_EXECUTED_BIT as i32 } else { 0i32 }
                    | if was_tiered_up { FUNCTION_TIERED_UP_BIT as i32 } else { 0 }) as u8,
            );
            declared_index += 1;
        }
    }
}

impl rt::Destroy for ProfileGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfileGenerator) { ProfileGenerator::destroy(this) }
}

pub unsafe fn deserialize_type_feedback(decoder: *mut Decoder, module: *const WasmModule) {
    let _mutex_guard = rt::scoped(MutexGuard::new(&raw mut (*(module as *mut WasmModule)).type_feedback.mutex));
    let feedback_for_function = &raw mut (*(module as *mut WasmModule)).type_feedback.feedback_for_function;
    let num_entries = Decoder::consume_u32v(decoder, c"num function entries".as_ptr());
    check_le_3!(num_entries, (*module).num_declared_functions, c"num_entries <= module->num_declared_functions");
    let mut missing_entries = num_entries;
    while missing_entries > 0 {
        {
            rt::scoped!(FunctionTypeFeedback, function_feedback = FunctionTypeFeedback::new());
            let mut function_index = Decoder::consume_u32v(decoder, c"function index".as_ptr());
            // Deserialize {feedback_vector}.
            let feedback_vector_size = Decoder::consume_u32v(decoder, c"feedback vector size".as_ptr());
            {
                rt::temp!(t, UniqueArray<CallSiteFeedback>);
                <UniqueArray<CallSiteFeedback>>::new_for_overwrite_call_site_feedback(
                    t.p(),
                    feedback_vector_size as usize,
                );
                <UniqueArray<CallSiteFeedback>>::assign_2(&raw mut function_feedback.feedback_vector, t.live());
            }
            for feedback in rt::each(
                <UniqueArray<CallSiteFeedback>>::begin(&raw const function_feedback.feedback_vector),
                <UniqueArray<CallSiteFeedback>>::end(&raw const function_feedback.feedback_vector),
            ) {
                let num_cases = Decoder::consume_i32v(decoder, c"num cases".as_ptr());
                if num_cases == 0 {
                    // no feedback
                    continue;
                }
                if num_cases == 1 {
                    // monomorphic
                    let called_function_index = Decoder::consume_i32v(decoder, c"function index".as_ptr());
                    let call_count = Decoder::consume_i32v(decoder, c"call count".as_ptr());
                    CallSiteFeedback::assign_move(
                        feedback,
                        &mut rt::scoped(CallSiteFeedback::with_function_index(called_function_index, call_count)).0,
                    );
                } else {
                    // polymorphic
                    let polymorphic = rt::operator_new_array(rt::array_size::<PolymorphicCase>(num_cases as usize, 0))
                        as *mut PolymorphicCase;
                    for i in 0..num_cases {
                        (*polymorphic.offset(i as isize)).function_index =
                            Decoder::consume_i32v(decoder, c"function index".as_ptr());
                        (*polymorphic.offset(i as isize)).absolute_call_frequency =
                            Decoder::consume_i32v(decoder, c"call count".as_ptr());
                    }
                    CallSiteFeedback::assign_move(
                        feedback,
                        &mut rt::scoped(CallSiteFeedback::with_polymorphic_cases(polymorphic, num_cases)).0,
                    );
                }
            }
            // Deserialize {call_targets}.
            let num_call_targets = Decoder::consume_u32v(decoder, c"num call targets".as_ptr());
            {
                rt::temp!(t, UniqueArray<u32>);
                <UniqueArray<u32>>::new_for_overwrite(t.p(), num_call_targets as usize);
                <UniqueArray<u32>>::assign(&raw mut function_feedback.call_targets, t.live());
            }
            for call_target in rt::each(
                <UniqueArray<u32>>::begin(&raw const function_feedback.call_targets),
                <UniqueArray<u32>>::end(&raw const function_feedback.call_targets),
            ) {
                *call_target = Decoder::consume_u32v(decoder, c"call target".as_ptr());
            }
            // Finally, insert the new feedback into the map. Overwrite existing
            // feedback, but check for consistency.
            let pair { first: feedback_it, second: is_new } = UnorderedMapFunctionTypeFeedback::emplace_u32(
                feedback_for_function,
                &raw mut function_index,
                &raw mut function_feedback,
            );
            if !is_new {
                let old_feedback = &raw mut (*feedback_it.arrow()).second;
                check!(<UniqueArray<CallSiteFeedback>>::empty(&raw const (*old_feedback).feedback_vector) || <UniqueArray<CallSiteFeedback>>::size(&raw const (*old_feedback).feedback_vector) == feedback_vector_size as usize, c"old_feedback.feedback_vector.empty() || old_feedback.feedback_vector.size() == feedback_vector_size");
                let _cmp = cmp_eq_impl_11::<*const UniqueArray<u32>, u32>(
                    &raw const (*old_feedback).call_targets,
                    &raw const function_feedback.call_targets,
                );
                rt::check!(_cmp, v8_fatal, c"old_feedback.call_targets == function_feedback.call_targets");
                swap_mut_call_site_feedback(
                    &raw mut (*old_feedback).feedback_vector,
                    &raw mut function_feedback.feedback_vector,
                );
            }
        }
        missing_entries -= 1;
    }
}

pub unsafe fn deserialize_tiering_information(
    decoder: *mut Decoder,
    module: *const WasmModule,
) -> unique_ptr<ProfileInformation, default_delete<ProfileInformation>> {
    rt::scoped!(vector<u32, allocator<u32>>, executed_functions = vector::<u32, allocator<u32>>::new());
    rt::scoped!(vector<u32, allocator<u32>>, tiered_up_functions = vector::<u32, allocator<u32>>::new());
    let start = (*module).num_imported_functions;
    let end = start.wrapping_add((*module).num_declared_functions);
    let mut func_index = start;
    while func_index < end {
        let tiering_info = Decoder::consume_u8(decoder, c"tiering info".as_ptr());
        check_eq!(0, tiering_info as i32 & !3, c"0 == tiering_info & ~3");
        let was_executed = (tiering_info & FUNCTION_EXECUTED_BIT) != 0;
        let was_tiered_up = (tiering_info & FUNCTION_TIERED_UP_BIT) != 0;
        if was_tiered_up {
            vector::<u32, allocator<u32>>::push_back_copy(&raw mut tiered_up_functions, func_index);
        }
        if was_executed {
            vector::<u32, allocator<u32>>::push_back_copy(&raw mut executed_functions, func_index);
        }
        func_index = func_index.wrapping_add(1);
    }
    make_unique_profile_information(&raw mut executed_functions, &raw mut tiered_up_functions)
}

pub unsafe fn restore_profile_data(
    module: *const WasmModule,
    profile_data: Vector<u8>,
) -> unique_ptr<ProfileInformation, default_delete<ProfileInformation>> {
    rt::scoped!(Decoder, decoder = Decoder::with_start(profile_data.begin(), profile_data.end(), 0));
    deserialize_type_feedback(&raw mut decoder, module);
    let mut pgo_info = deserialize_tiering_information(&raw mut decoder, module);
    let _pgo_info = rt::guard(&raw mut pgo_info);
    check!(Decoder::ok(&raw const decoder), c"decoder.ok()");
    let _cmp = cmp_eq_impl_9::<u8>(Decoder::pc(&raw const decoder), Decoder::end(&raw const decoder));
    rt::check!(_cmp, v8_fatal, c"decoder.pc() == decoder.end()");
    core::mem::forget(_pgo_info);
    pgo_info
}

pub unsafe fn dump_profile_to_file(
    module: *const WasmModule,
    wire_bytes: ConstVector<u8>,
    tiering_budget_array: *mut atomic<u32, AtomicBaseTrue<u32>>,
) {
    check!(!wire_bytes.empty(), c"!wire_bytes.empty()");
    // File are named `profile-wasm-<hash>`.
    // We use the same hash as for reported scripts, to make it easier to
    // correlate files to wasm modules (see {create_wasm_script}).
    let hash = get_wire_bytes_hash(wire_bytes) as u32;
    rt::local!(filename, array<i8, 32>);
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 32>, 32>(filename), c"profile-wasm-%08x".as_ptr(), rt::va!(hash));
    rt::object!(profile_generator = ProfileGenerator::construct(module, tiering_budget_array));
    let mut profile_data = rt::room!(UniqueArray<u8>);
    ProfileGenerator::get_profile_data(&raw mut profile_data, profile_generator);
    let _profile_data = rt::guard(&raw mut profile_data);
    print_f(
        c"Dumping Wasm PGO data to file '%s' (module size %zu, %u declared functions, %zu bytes PGO data)\n".as_ptr(),
        rt::va!(
            array::<i8, 32>::data_mut(filename),
            wire_bytes.size(),
            (*module).num_declared_functions,
            <UniqueArray<u8>>::size(&raw const profile_data)
        ),
    );
    let file = OS::f_open(array::<i8, 32>::data_mut(filename), c"wb".as_ptr());
    if !file.is_null() {
        let written = fwrite(
            <UniqueArray<u8>>::begin(&raw const profile_data) as *const rt::c_void,
            1,
            <UniqueArray<u8>>::size(&raw const profile_data),
            file,
        );
        check_eq_3!(<UniqueArray<u8>>::size(&raw const profile_data), written, c"profile_data.size() == written");
        fclose(file);
    }
}

pub unsafe fn load_profile_from_file(
    module: *const WasmModule,
    wire_bytes: ConstVector<u8>,
) -> unique_ptr<ProfileInformation, default_delete<ProfileInformation>> {
    check!(!wire_bytes.empty(), c"!wire_bytes.empty()");
    // File are named `profile-wasm-<hash>`.
    // We use the same hash as for reported scripts, to make it easier to
    // correlate files to wasm modules (see {create_wasm_script}).
    let hash = get_wire_bytes_hash(wire_bytes) as u32;
    rt::local!(filename, array<i8, 32>);
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 32>, 32>(filename), c"profile-wasm-%08x".as_ptr(), rt::va!(hash));
    let file = OS::f_open(array::<i8, 32>::data_mut(filename), c"rb".as_ptr());
    if file.is_null() {
        print_f(
            c"No Wasm PGO data found: Cannot open file '%s'\n".as_ptr(),
            rt::va!(array::<i8, 32>::data_mut(filename)),
        );
        return unique_ptr::new();
    }
    fseek(file, 0, 2);
    let size = ftell(file) as usize;
    rewind(file);
    print_f(
        c"Loading Wasm PGO data from file '%s' (%zu bytes)\n".as_ptr(),
        rt::va!(array::<i8, 32>::data_mut(filename), size),
    );
    let mut profile_data = rt::room!(UniqueArray<u8>);
    <UniqueArray<u8>>::new_for_overwrite(&raw mut profile_data, size);
    let _profile_data = rt::guard(&raw mut profile_data);
    let mut read: usize = 0;
    while read < size {
        read = read.wrapping_add(fread(
            <UniqueArray<u8>>::begin(&raw const profile_data).add(read) as *mut rt::c_void,
            1,
            size.wrapping_sub(read),
            file,
        ));
        check!(ferror(file) == 0, c"!ferror(file)");
    }
    fclose(file);
    restore_profile_data(module, Vector::<u8>::from_span(<UniqueArray<u8>>::as_span(&raw const profile_data)))
}
