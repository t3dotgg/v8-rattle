// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/numbers/math-random.cc, src/numbers/math-random.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::common::globals::{allocation_type, kSystemPointerSize};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle_Context, DirectHandle_PodArray_State};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{
    Cast_Context_Object_Tagged, Cast_FixedDoubleArray_00e1, Cast_FixedDoubleArray_19de,
    Cast_PodArray_State_ByteArray_Tagged,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::pod_array::{PodArrayBase_State_ByteArray, PodArray_State};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_ByteArray, Tagged_Context, Tagged_Object, Tagged_Union_Undefined_FixedDoubleArray,
};
use crate::src::roots::roots::ReadOnlyRoots;

// Use RefillCache on 32-bit architecture since CSA/Torque can't generate
// code operating with 64-bit values.
pub const kUseRefillCache: bool = kSystemPointerSize == 4;

impl MathRandom {
    pub unsafe fn InitializeContext(isolate: *mut Isolate, native_context: DirectHandle_Context) {
        let pod =
            DirectHandle_PodArray_State::new_PodArray_State(PodArray_State::New(isolate, 1, allocation_type::kOld));
        Context::set_math_random_state(
            native_context.op_arrow().op_arrow().op_arrow(),
            Tagged_ByteArray::new_PodArray_State(pod.op_deref()),
        );
        Self::ResetContext(native_context.op_deref());
        if kUseRefillCache {
            let cache = Cast_FixedDoubleArray_19de(
                FactoryBase_Factory::NewFixedDoubleArray(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    Self::kCacheSize as u32,
                    allocation_type::kYoung,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            for i in 0..Self::kCacheSize {
                FixedDoubleArray::set(cache.op_arrow().op_arrow(), i as u32, 0.0);
            }
            Context::set_math_random_cache(
                native_context.op_arrow().op_arrow().op_arrow(),
                Tagged_Union_Undefined_FixedDoubleArray::new_FixedDoubleArray(cache.op_deref()),
            );
        } else {
            Context::set_math_random_cache(
                native_context.op_arrow().op_arrow().op_arrow(),
                Tagged_Union_Undefined_FixedDoubleArray::new_ReadOnly_Undefined(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                ),
            );
        }
    }

    pub unsafe fn ResetContext(native_context: Tagged_Context) {
        Context::set_math_random_index(native_context.op_arrow(), Smi::zero());
        let state = MathRandom_State { s0: 0, s1: 0 };
        PodArrayBase_State_ByteArray::set(
            Cast_PodArray_State_ByteArray_Tagged(
                Context::math_random_state(native_context.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *mut PodArrayBase_State_ByteArray,
            0,
            &raw const state,
        );
    }

    pub unsafe fn InitializeAndMaybeRefillCache(isolate: *mut Isolate, raw_native_context: usize) -> usize {
        let native_context =
            Cast_Context_Object_Tagged(Tagged_Object::new_usize(raw_native_context), SourceLocation::CurrentIfDebug());
        let pod = Cast_PodArray_State_ByteArray_Tagged(
            Context::math_random_state(native_context.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        let mut state = PodArrayBase_State_ByteArray::get(pod.op_arrow() as *mut PodArrayBase_State_ByteArray, 0);
        // Initialize state if not yet initialized. If a fixed random seed was
        // requested, use it to reset our state the first time a script asks for
        // random numbers in this context. This ensures the script sees a consistent
        // sequence.
        if state.s0 == 0 && state.s1 == 0 {
            let mut seed: usize = 0;
            if (*v8_flags.p()).random_seed.to_i32() != 0 {
                seed = (*v8_flags.p()).random_seed.to_i32() as usize;
            } else {
                RandomNumberGenerator::NextBytes(
                    Isolate::random_number_generator(isolate),
                    &raw mut seed as *mut rt::c_void,
                    size_of::<usize>(),
                );
            }
            state.s0 = RandomNumberGenerator::MurmurHash3(seed);
            state.s1 = RandomNumberGenerator::MurmurHash3(!seed);
            rt::check!(state.s0 != 0 || state.s1 != 0, V8_Fatal, c"state.s0 != 0 || state.s1 != 0");
        }
        if !kUseRefillCache {
            PodArrayBase_State_ByteArray::set(pod.op_arrow() as *mut PodArrayBase_State_ByteArray, 0, &raw const state);
            return Smi::zero().base.ptr();
        }
        let cache = Cast_FixedDoubleArray_00e1(
            Context::math_random_cache(native_context.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        // Create random numbers.
        let mut i: i32 = Self::kCacheSize - 1;
        while i >= 0 {
            // Generate random numbers using xorshift128+.
            let random = RandomNumberGenerator::XorShift128(&raw mut state.s0, &raw mut state.s1);
            FixedDoubleArray::set(cache.op_arrow(), i as u32, RandomNumberGenerator::ToDouble(random));
            i = i.wrapping_sub(1);
        }
        PodArrayBase_State_ByteArray::set(pod.op_arrow() as *mut PodArrayBase_State_ByteArray, 0, &raw const state);
        let new_index = Smi::FromInt(Self::kCacheSize);
        Context::set_math_random_index(native_context.op_arrow(), new_index);
        new_index.base.ptr()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathRandom {
    pub _empty: u8,
}

impl MathRandom {
    pub const kCacheSize: i32 = 64;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathRandom_State {
    pub s0: usize,
    pub s1: usize,
}
