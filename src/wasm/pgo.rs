// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/pgo.cc, src/wasm/pgo.h

use crate::imports::{ferror, fseek, ftell, fwrite, rewind};
use crate::lib::algorithm::sort_wrap_iter;
use crate::lib::array::array;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::span::span;
use crate::lib::unordered_map::eq_hash_const_iterator;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::src::base::logging::{check, check_eq, check_le, cmp_eq_impl_7, v8_fatal};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::wrappers::fclose;
use crate::src::base::strings::snprintf;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_zone_buffer};
use crate::src::base::vector::{Vector, vector_of_vector_2};
use crate::src::copies::lib::memory::make_unique_with_args_profile_information;
use crate::src::copies::lib::utility::swap_mut_call_site_feedback;
use crate::src::utils::utils::printf;
use crate::src::wasm::decoder::Decoder;
use crate::src::wasm::module_compiler::initial_tiering_budget;
use crate::src::wasm::wasm_module::{
    CallSiteFeedback, FunctionTypeFeedback, PolymorphicCase, WasmModule, get_wire_bytes_hash,
};
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileInformation {
    pub executed_functions: vector<u32, allocator<u32>>,
    pub tiered_up_functions: vector<u32, allocator<u32>>,
}

impl ProfileInformation {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.tiered_up_functions.destroy();
        self.executed_functions.destroy();
    }

    #[inline]
    pub unsafe fn new(
        executed_functions: Ptr<vector<u32, allocator<u32>>>,
        tiered_up_functions: Ptr<vector<u32, allocator<u32>>>,
    ) -> Self {
        Self {
            executed_functions: vector::new_move(executed_functions),
            tiered_up_functions: vector::new_move(tiered_up_functions),
        }
    }

    #[inline]
    pub unsafe fn executed_functions(&self) -> Vector<u32> { vector_of_vector_2(self.executed_functions.p()) }

    #[inline]
    pub unsafe fn tiered_up_functions(&self) -> Vector<u32> { vector_of_vector_2(self.tiered_up_functions.p()) }
}

pub const FUNCTION_EXECUTED_BIT: u8 = 1 << 0;

pub const FUNCTION_TIERED_UP_BIT: u8 = 1 << 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileGenerator {
    pub module: Ptr<WasmModule>,
    pub allocator: AccountingAllocator,
    pub zone: Zone,
    pub type_feedback_mutex_guard: MutexGuard,
    pub tiering_budget_array: Ptr<atomic<u32, __atomic_base<u32>>>,
}

impl ProfileGenerator {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.type_feedback_mutex_guard.destroy();
        self.zone.destroy();
        self.allocator.destroy();
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        module: Ptr<WasmModule>,
        tiering_budget_array: Ptr<atomic<u32, __atomic_base<u32>>>,
    ) {
        self.m().module = module;
        self.allocator.construct();
        self.zone.construct(self.allocator.p(), c"wasm::ProfileGenerator".p());
        self.m().type_feedback_mutex_guard = MutexGuard::new(module.type_feedback.mutex.p());
        self.m().tiering_budget_array = tiering_budget_array;
    }

    #[inline]
    pub unsafe fn get_profile_data(&self, ret: Ptr<UniqueArray<u8>>) {
        let mut buffer = ZoneBuffer::new(self.zone.p(), ZoneBuffer::INITIAL_SIZE);
        self.serialize_type_feedback(buffer.p());
        self.serialize_tiering_info(buffer.p());
        unique_copy_of_zone_buffer(ret, buffer.p());
    }

    #[inline]
    pub unsafe fn serialize_type_feedback(&self, buffer: Ptr<ZoneBuffer>) {
        let feedback_for_function = self.module.type_feedback.feedback_for_function.p();
        // Get an ordered list of function indexes, so we generate deterministic
        // data.
        rt::scoped!(vector<u32, allocator<u32>>, ordered_function_indexes = vector::<u32, allocator<u32>>::new());
        ordered_function_indexes.reserve(feedback_for_function.size());
        let begin = feedback_for_function.begin();
        let end = feedback_for_function.end();
        while !eq_hash_const_iterator(begin, end) {
            'next: {
                let entry = begin.deref();
                // Skip functions for which we have no feedback.
                if entry.second.feedback_vector.empty() {
                    break 'next;
                }
                ordered_function_indexes.push_back_copy(entry.first);
            }
            begin.inc();
        }
        sort_wrap_iter(ordered_function_indexes.begin_mut(), ordered_function_indexes.end_mut());
        buffer.write_u32v(ordered_function_indexes.size() as u32);
        for func_index in rt::values(ordered_function_indexes.begin_mut().__i, ordered_function_indexes.end_mut().__i) {
            buffer.write_u32v(func_index);
            // Serialize {feedback_vector}.
            let feedback = feedback_for_function.at(func_index.p());
            buffer.write_u32v(feedback.feedback_vector.size() as u32);
            for call_site_feedback in rt::each(feedback.feedback_vector.begin(), feedback.feedback_vector.end()) {
                let cases = call_site_feedback.num_cases();
                buffer.write_i32v(cases);
                for i in 0..cases {
                    buffer.write_i32v(call_site_feedback.function_index(i));
                    buffer.write_i32v(call_site_feedback.call_count(i));
                }
            }
            // Serialize {call_targets}.
            buffer.write_u32v(feedback.call_targets.size() as u32);
            for call_target in rt::values(feedback.call_targets.begin(), feedback.call_targets.end()) {
                buffer.write_u32v(call_target);
            }
        }
    }

    #[inline]
    pub unsafe fn serialize_tiering_info(&self, buffer: Ptr<ZoneBuffer>) {
        let feedback_for_function = self.module.type_feedback.feedback_for_function.p();
        let mut declared_index: u32 = 0;
        while declared_index < self.module.num_declared_functions {
            let func_index = declared_index.wrapping_add(self.module.num_imported_functions);
            let feedback_it = feedback_for_function.find_2(func_index.p());
            let prio: i32 = if eq_hash_const_iterator(feedback_it, feedback_for_function.end()) {
                0
            } else {
                feedback_it.second.tierup_priority
            };
            rt::dcheck!(0 <= prio);
            let initial_budget = initial_tiering_budget(self.module.functions.index(func_index as usize));
            let remaining_budget = self.tiering_budget_array.offset(declared_index as isize).load(MEMORY_ORDER_RELAXED);
            rt::dcheck!(!(prio == 0) || initial_budget >= remaining_budget);
            let was_tiered_up = prio > 0;
            let was_executed = was_tiered_up || remaining_budget != initial_budget;
            // TODO(13209): Make this less V8-specific for productionization.
            buffer.write_u8(
                (if was_executed { FUNCTION_EXECUTED_BIT as i32 } else { 0i32 }
                    | if was_tiered_up { FUNCTION_TIERED_UP_BIT as i32 } else { 0 }) as u8,
            );
            declared_index += 1;
        }
    }
}

impl rt::Destroy for ProfileGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfileGenerator) { ProfileGenerator::destroy(&*this) }
}

pub unsafe fn deserialize_type_feedback(decoder: Ptr<Decoder>, module: Ptr<WasmModule>) {
    let _mutex_guard = rt::scoped(MutexGuard::new(module.type_feedback.mutex.p()));
    let feedback_for_function = module.type_feedback.feedback_for_function.p();
    let num_entries = decoder.consume_u32v(c"num function entries".p());
    check_le!(num_entries, module.num_declared_functions, c"num_entries <= module->num_declared_functions");
    let mut missing_entries = num_entries;
    while missing_entries > 0 {
        {
            rt::scoped!(FunctionTypeFeedback, function_feedback = FunctionTypeFeedback::new());
            let mut function_index = decoder.consume_u32v(c"function index".p());
            // Deserialize {feedback_vector}.
            let feedback_vector_size = decoder.consume_u32v(c"feedback vector size".p());
            {
                rt::object!(
                    t = UniqueArray::<CallSiteFeedback>::new_for_overwrite_call_site_feedback(
                        feedback_vector_size as usize
                    )
                );
                function_feedback.feedback_vector.assign(t);
            }
            for feedback in rt::each(function_feedback.feedback_vector.begin(), function_feedback.feedback_vector.end())
            {
                let num_cases = decoder.consume_i32v(c"num cases".p());
                if num_cases == 0 {
                    // no feedback
                    continue;
                }
                if num_cases == 1 {
                    // monomorphic
                    let called_function_index = decoder.consume_i32v(c"function index".p());
                    let call_count = decoder.consume_i32v(c"call count".p());
                    feedback.assign_move(Ptr::to(
                        &mut rt::scoped(CallSiteFeedback::with_function_index(called_function_index, call_count)).0,
                    ));
                } else {
                    // polymorphic
                    let polymorphic = rt::operator_new_array(rt::array_size::<PolymorphicCase>(num_cases as usize, 0))
                        .cast::<PolymorphicCase>();
                    for i in 0..num_cases {
                        polymorphic.offset(i as isize).m().function_index = decoder.consume_i32v(c"function index".p());
                        polymorphic.offset(i as isize).m().absolute_call_frequency =
                            decoder.consume_i32v(c"call count".p());
                    }
                    feedback.assign_move(Ptr::to(
                        &mut rt::scoped(CallSiteFeedback::with_polymorphic_cases(polymorphic, num_cases)).0,
                    ));
                }
            }
            // Deserialize {call_targets}.
            let num_call_targets = decoder.consume_u32v(c"num call targets".p());
            {
                rt::object!(t = UniqueArray::<u32>::new_for_overwrite(num_call_targets as usize));
                function_feedback.call_targets.assign(t);
            }
            for call_target in rt::each(function_feedback.call_targets.begin(), function_feedback.call_targets.end()) {
                *call_target.m() = decoder.consume_u32v(c"call target".p());
            }
            // Finally, insert the new feedback into the map. Overwrite existing
            // feedback, but check for consistency.
            let pair { first: feedback_it, second: is_new } =
                feedback_for_function.emplace_ref(function_index.p(), function_feedback.p());
            if !is_new {
                let old_feedback = feedback_it.second.p();
                check!(old_feedback.feedback_vector.empty() || old_feedback.feedback_vector.size() == feedback_vector_size as usize, c"old_feedback.feedback_vector.empty() || old_feedback.feedback_vector.size() == feedback_vector_size");
                let _cmp = cmp_eq_impl_7(old_feedback.call_targets.p(), function_feedback.call_targets.p());
                rt::check!(_cmp, v8_fatal, c"old_feedback.call_targets == function_feedback.call_targets");
                swap_mut_call_site_feedback(old_feedback.feedback_vector.p(), function_feedback.feedback_vector.p());
            }
        }
        missing_entries -= 1;
    }
}

pub unsafe fn deserialize_tiering_information(
    decoder: Ptr<Decoder>,
    module: Ptr<WasmModule>,
) -> unique_ptr<ProfileInformation, default_delete<ProfileInformation>> {
    rt::scoped!(vector<u32, allocator<u32>>, executed_functions = vector::<u32, allocator<u32>>::new());
    rt::scoped!(vector<u32, allocator<u32>>, tiered_up_functions = vector::<u32, allocator<u32>>::new());
    let start = module.num_imported_functions;
    let end = start.wrapping_add(module.num_declared_functions);
    let mut func_index = start;
    while func_index < end {
        let tiering_info = decoder.consume_u8(c"tiering info".p());
        check_eq!(0, tiering_info as i32 & !3, c"0 == tiering_info & ~3");
        let was_executed = (tiering_info & FUNCTION_EXECUTED_BIT) != 0;
        let was_tiered_up = (tiering_info & FUNCTION_TIERED_UP_BIT) != 0;
        if was_tiered_up {
            tiered_up_functions.push_back_copy(func_index);
        }
        if was_executed {
            executed_functions.push_back_copy(func_index);
        }
        func_index = func_index.wrapping_add(1);
    }
    make_unique_with_args_profile_information(executed_functions.p(), tiered_up_functions.p())
}

pub unsafe fn restore_profile_data(
    module: Ptr<WasmModule>,
    profile_data: Vector<u8>,
) -> unique_ptr<ProfileInformation, default_delete<ProfileInformation>> {
    rt::scoped!(Decoder, decoder = Decoder::with_start(profile_data.begin(), profile_data.end(), 0));
    deserialize_type_feedback(decoder.p(), module);
    let mut pgo_info = deserialize_tiering_information(decoder.p(), module);
    let _pgo_info = rt::guard(pgo_info.p());
    check!(decoder.ok(), c"decoder.ok()");
    check_eq!(decoder.pc(), decoder.end(), c"decoder.pc() == decoder.end()");
    core::mem::forget(_pgo_info);
    pgo_info
}

pub unsafe fn dump_profile_to_file(
    module: Ptr<WasmModule>,
    wire_bytes: Vector<u8>,
    tiering_budget_array: Ptr<atomic<u32, __atomic_base<u32>>>,
) {
    check!(!wire_bytes.empty(), c"!wire_bytes.empty()");
    // File are named `profile-wasm-<hash>`.
    // We use the same hash as for reported scripts, to make it easier to
    // correlate files to wasm modules (see {create_wasm_script}).
    let hash = get_wire_bytes_hash(wire_bytes) as u32;
    rt::local!(filename, array<i8, 32>);
    snprintf(span::from_array_mut(filename), c"profile-wasm-%08x".p(), rt::va!(hash));
    rt::object!(profile_generator = ProfileGenerator::construct(module, tiering_budget_array));
    rt::object!(UniqueArray<u8>, mut profile_data = profile_generator.get_profile_data());
    printf(
        c"Dumping Wasm PGO data to file '%s' (module size %zu, %u declared functions, %zu bytes PGO data)\n".p(),
        rt::va!(filename.data_mut(), wire_bytes.size(), module.num_declared_functions, profile_data.size()),
    );
    let file = OS::f_open(filename.data_mut(), c"wb".p());
    if !file.is_null() {
        let written = fwrite(profile_data.begin().raw() as *const rt::c_void, 1, profile_data.size(), file.raw());
        check_eq!(profile_data.size(), written, c"profile_data.size() == written");
        fclose(file);
    }
}

pub unsafe fn load_profile_from_file(
    module: Ptr<WasmModule>,
    wire_bytes: Vector<u8>,
) -> unique_ptr<ProfileInformation, default_delete<ProfileInformation>> {
    check!(!wire_bytes.empty(), c"!wire_bytes.empty()");
    // File are named `profile-wasm-<hash>`.
    // We use the same hash as for reported scripts, to make it easier to
    // correlate files to wasm modules (see {create_wasm_script}).
    let hash = get_wire_bytes_hash(wire_bytes) as u32;
    rt::local!(filename, array<i8, 32>);
    snprintf(span::from_array_mut(filename), c"profile-wasm-%08x".p(), rt::va!(hash));
    let file = OS::f_open(filename.data_mut(), c"rb".p());
    if file.is_null() {
        printf(c"No Wasm PGO data found: Cannot open file '%s'\n".p(), rt::va!(filename.data_mut()));
        return unique_ptr::new();
    }
    fseek(file.raw(), 0, 2);
    let size = ftell(file.raw()) as usize;
    rewind(file.raw());
    printf(c"Loading Wasm PGO data from file '%s' (%zu bytes)\n".p(), rt::va!(filename.data_mut(), size));
    rt::object!(mut profile_data = UniqueArray::<u8>::new_for_overwrite(size));
    let mut read: usize = 0;
    while read < size {
        read = read.wrapping_add(fread(
            profile_data.begin().add(read).raw() as *mut rt::c_void,
            1,
            size.wrapping_sub(read),
            file.raw(),
        ));
        check!(ferror(file.raw()) == 0, c"!ferror(file)");
    }
    fclose(file);
    restore_profile_data(module, Vector::from_span(profile_data.as_span()))
}
