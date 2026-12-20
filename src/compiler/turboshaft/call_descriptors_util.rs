// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/call-descriptors-util.h

use crate::src::base::small_vector::SmallVector;
use crate::src::compiler::turboshaft::assembler::ArgumentsToVector;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::base::small_vector::INLINE_SIZE_8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexTag<const I: usize> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexTag0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallDescriptorBuilder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoArguments {
    pub _empty: u8,
}

impl CallDescriptorBuilder {
    #[inline]
    pub unsafe fn arguments_to_vector_no_arguments(ret: *mut SmallVector<OpIndex, 8>, args: NoArguments) {
        SmallVector::construct::<{ INLINE_SIZE_8 }>(ret);
        let _result = rt::guard(ret);
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector<A: Copy>(ret: *mut SmallVector<OpIndex, 8>, args: *const A)
    where
        A: CollectArguments,
    {
        SmallVector::construct::<{ INLINE_SIZE_8 }>(ret);
        let _result = rt::guard(ret);
        <A as CollectArguments>::collect_arguments(args, ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }
}

pub trait CollectArguments: Sized {
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    );
}

rt::forward!(CallDescriptorBuilder as ArgumentsToVector<NoArguments, NoArguments>: arguments_to_vector(ret: *mut SmallVector<OpIndex, 8>, args: NoArguments) = Self::arguments_to_vector_no_arguments);

impl<A: Copy> ArgumentsToVector<*const A, A> for CallDescriptorBuilder
where
    A: CollectArguments,
{
    #[inline(always)]
    unsafe fn arguments_to_vector(ret: *mut SmallVector<OpIndex, 8>, args: *const A) {
        CallDescriptorBuilder::arguments_to_vector::<A>(ret, args)
    }
}
