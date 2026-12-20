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
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::pod_array::{PodArray, PodArrayBase};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_Object, Tagged_Union_Undefined_FixedDoubleArray, internal_Tagged_c3d49,
};
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::roots::roots::ReadOnlyRoots;

/// Use RefillCache on 32-bit architecture since CSA/Torque can't generate
/// code operating with 64-bit values.
pub const kUseRefillCache: bool = kSystemPointerSize == 4;

impl MathRandom {
    pub unsafe fn InitializeContext(isolate: *mut Isolate, native_context: DirectHandle<Context>) {
        let pod = DirectHandle::<PodArray<MathRandom_State>>::internal_new_T_674_f08ef(
            PodArray::<MathRandom_State>::New(isolate, 1, allocation_type::kOld),
        );
        Context::set_math_random_state(
            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_c3d49::<ByteArray, Tagged_HeapObject>::internal_new_T_768_2b277::<PodArray<MathRandom_State>>(
                pod.internal_op_deref_const_6bcd5(),
            ),
        );
        Self::ResetContext(native_context.internal_op_deref_const_6bcd5());
        if kUseRefillCache {
            let cache = internal_Cast_T_SourceLocation_520_d4b93::<FixedArrayBase, FixedDoubleArray>(
                FactoryBase::<Factory>::internal_NewFixedDoubleArray_u32_AllocationType_461a8(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    Self::kCacheSize as u32,
                    allocation_type::kYoung,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            for i in 0..Self::kCacheSize {
                FixedDoubleArray::set(cache.internal_op_arrow_const_e867b().op_arrow(), i as u32, 0.0);
            }
            Context::set_math_random_cache(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_Undefined_FixedDoubleArray::internal_new_T_674_418ab::<FixedDoubleArray>(
                    cache.internal_op_deref_const_a21ff(),
                ),
            );
        } else {
            Context::set_math_random_cache(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_Undefined_FixedDoubleArray::internal_new_T_674_75701::<Undefined>(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                ),
            );
        }
    }

    pub unsafe fn ResetContext(native_context: internal_Tagged_c3d49<Context, Tagged_HeapObject>) {
        Context::set_math_random_index(native_context.op_arrow(), Smi::zero());
        let state = MathRandom_State { s0: 0, s1: 0 };
        PodArrayBase::<MathRandom_State, ByteArray>::internal_set_u32_T_1f921(
            internal_Cast_T_SourceLocation_520_d1ea1::<ByteArray, PodArray<MathRandom_State>>(
                Context::math_random_state(native_context.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *mut PodArrayBase<MathRandom_State, ByteArray>,
            0,
            &raw const state,
        );
    }

    /// Takes native context as a raw Address for ExternalReference usage.
    /// Returns a tagged Smi as a raw Address.
    pub unsafe fn InitializeAndMaybeRefillCache(isolate: *mut Isolate, raw_native_context: usize) -> usize {
        let native_context = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Context>(
            Tagged_Object::new_usize(raw_native_context),
            SourceLocation::CurrentIfDebug(),
        );
        let pod = internal_Cast_T_SourceLocation_520_d1ea1::<ByteArray, PodArray<MathRandom_State>>(
            Context::math_random_state(native_context.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        let mut state = PodArrayBase::<MathRandom_State, ByteArray>::internal_get_u32_4c8b7(
            pod.op_arrow() as *mut PodArrayBase<MathRandom_State, ByteArray>,
            0,
        );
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
            PodArrayBase::<MathRandom_State, ByteArray>::internal_set_u32_T_1f921(
                pod.op_arrow() as *mut PodArrayBase<MathRandom_State, ByteArray>,
                0,
                &raw const state,
            );
            return Smi::zero().base.ptr();
        }
        let cache = internal_Cast_T_SourceLocation_520_31341::<
            internal_Union_e13b5<Undefined, FixedDoubleArray>,
            FixedDoubleArray,
        >(Context::math_random_cache(native_context.op_arrow()), SourceLocation::CurrentIfDebug());
        // Create random numbers.
        let mut i = Self::kCacheSize - 1;
        while i >= 0 {
            // Generate random numbers using xorshift128+.
            let random = RandomNumberGenerator::XorShift128(&raw mut state.s0, &raw mut state.s1);
            FixedDoubleArray::set(cache.op_arrow(), i as u32, RandomNumberGenerator::ToDouble(random));
            i = i.wrapping_sub(1);
        }
        PodArrayBase::<MathRandom_State, ByteArray>::internal_set_u32_T_1f921(
            pod.op_arrow() as *mut PodArrayBase<MathRandom_State, ByteArray>,
            0,
            &raw const state,
        );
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
