// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/call-tester.h

use std::marker::PhantomData;
use std::ptr;
use crate::src::codegen::signature::MachineSignature;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::{GeneratedCode, GeneratedCodeF64IsizeIsize_3, GeneratedCodeVoidVoid};
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::objects::code::Code;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::tagged::TaggedObject;
use crate::test_::common::c_signature::CSignature;
use crate::test_::common::call_tester::{CallHelper, CallHelperVtable};
use crate::test_::unittests::compiler::codegen_tester::RawMachineAssemblerTester;
use rt::{Place as _, Ptr, Text as _};

impl CallHelper<bool> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, csig: Ptr<MachineSignature>) {
        self.m().vptr = Ptr::new(rt::table!(CALL_HELPER_BOOL_VTABLE));
        self.m().csig = csig;
        self.m().isolate = isolate;
    }
}

impl CallHelper<f64> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, csig: Ptr<MachineSignature>) {
        self.m().vptr = Ptr::new(rt::table!(CALL_HELPER_F64_VTABLE));
        self.m().csig = csig;
        self.m().isolate = isolate;
    }
}

impl CallHelper<Ptr<i32>> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, csig: Ptr<MachineSignature>) {
        self.m().vptr = Ptr::new(rt::table!(CALL_HELPER_I32_PTR_VTABLE));
        self.m().csig = csig;
        self.m().isolate = isolate;
    }
}

impl CallHelper<i32> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, csig: Ptr<MachineSignature>) {
        self.m().vptr = Ptr::new(rt::table!(CALL_HELPER_I32_VTABLE));
        self.m().csig = csig;
        self.m().isolate = isolate;
    }

    #[inline]
    pub unsafe fn call_isize(&self, args: isize) -> i32 {
        CSignature::verify_params_isize(self.csig);
        let entry = self.generate();
        let fn_ = GeneratedCode::<unsafe fn(isize) -> i32>::from_address_i32_usize_isize(self.isolate.raw(), entry);
        fn_.call_sandboxed_with_arg(args)
    }

    #[inline]
    pub unsafe fn call_u32(&self, args: u32) -> i32 {
        CSignature::verify_params_u32(self.csig);
        let entry = self.generate();
        let fn_ = GeneratedCode::<unsafe fn(u32) -> i32>::from_address_i32_usize_u32(self.isolate.raw(), entry);
        fn_.call_sandboxed_with_arg(args)
    }

    #[inline]
    pub unsafe fn call_usize(&self, args: usize) -> i32 {
        CSignature::verify_params_usize(self.csig);
        let entry = self.generate();
        let fn_ = GeneratedCode::<unsafe fn(usize) -> i32>::from_address_i32_usize_usize(self.isolate.raw(), entry);
        fn_.call_sandboxed_with_arg(args)
    }

    #[inline]
    pub unsafe fn call_with_5_args(
        &self,
        args: Ptr<rt::c_void>,
        args_2: Ptr<rt::c_void>,
        args_3: Ptr<rt::c_void>,
        args_4: Ptr<rt::c_void>,
        args_5: Ptr<rt::c_void>,
    ) -> i32 {
        CSignature::verify_params_void_void_void(self.csig);
        let entry = self.generate();
        let fn_ = GeneratedCodeVoidVoid::from_address_i32_void_void(self.isolate.raw(), entry);
        fn_.call_sandboxed_with_5_args(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn call_with_arg_3(&self, args: Ptr<rt::c_void>) -> i32 {
        CSignature::verify_params_void(self.csig);
        let entry = self.generate();
        let fn_ =
            GeneratedCode::<unsafe fn(*mut rt::c_void) -> i32>::from_address_i32_usize_void(self.isolate.raw(), entry);
        fn_.call_sandboxed_with_arg_i32(args)
    }
}

impl CallHelper<isize> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, csig: Ptr<MachineSignature>) {
        self.m().vptr = Ptr::new(rt::table!(CALL_HELPER_ISIZE_VTABLE));
        self.m().csig = csig;
        self.m().isolate = isolate;
    }

    #[inline]
    pub unsafe fn call_isize_f64(
        &self,
        args: isize,
        args_2: f64,
        args_3: isize,
        args_4: f64,
        args_5: isize,
        args_6: f64,
        args_7: isize,
        args_8: f64,
        args_9: isize,
        args_10: f64,
        args_11: isize,
    ) -> isize {
        CSignature::verify_params_isize_isize_isize_2(self.csig);
        let entry = self.p().cast::<RawMachineAssemblerTester<isize>>().generate();
        let fn_ = GeneratedCodeF64IsizeIsize_3::from_address_isize_isize_isolate(self.isolate.raw(), entry);
        fn_.call_sandboxed_isize(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11)
    }

    #[inline]
    pub unsafe fn call_isize_isize(&self, args: isize, args_2: f64, args_3: isize) -> isize {
        CSignature::verify_params_isize_isize(self.csig);
        let entry = self.p().cast::<RawMachineAssemblerTester<isize>>().generate();
        let fn_ =
            GeneratedCode::<unsafe fn(isize, f64, isize) -> isize>::from_address_isize_isize(self.isolate.raw(), entry);
        fn_.call_sandboxed_with_3_args(args, args_2, args_3)
    }
}

impl CallHelper<i16> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, csig: Ptr<MachineSignature>) {
        self.m().vptr = Ptr::new(rt::table!(CALL_HELPER_I16_VTABLE));
        self.m().csig = csig;
        self.m().isolate = isolate;
    }
}

impl CallHelper<i8> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, csig: Ptr<MachineSignature>) {
        self.m().vptr = Ptr::new(rt::table!(CALL_HELPER_I8_VTABLE));
        self.m().csig = csig;
        self.m().isolate = isolate;
    }
}

impl CallHelper<u8> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, csig: Ptr<MachineSignature>) {
        self.m().vptr = Ptr::new(rt::table!(CALL_HELPER_U8_VTABLE));
        self.m().csig = csig;
        self.m().isolate = isolate;
    }
}

impl CallHelper<u32> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, csig: Ptr<MachineSignature>) {
        self.m().vptr = Ptr::new(rt::table!(CALL_HELPER_U32_VTABLE));
        self.m().csig = csig;
        self.m().isolate = isolate;
    }
}

impl CallHelper<usize> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, csig: Ptr<MachineSignature>) {
        self.m().vptr = Ptr::new(rt::table!(CALL_HELPER_USIZE_VTABLE));
        self.m().csig = csig;
        self.m().isolate = isolate;
    }
}

impl CallHelper<u16> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, csig: Ptr<MachineSignature>) {
        self.m().vptr = Ptr::new(rt::table!(CALL_HELPER_U16_VTABLE));
        self.m().csig = csig;
        self.m().isolate = isolate;
    }
}

impl CallHelper<TaggedObject> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, csig: Ptr<MachineSignature>) {
        self.m().vptr = Ptr::new(rt::table!(CALL_HELPER_OBJECT_VTABLE));
        self.m().csig = csig;
        self.m().isolate = isolate;
    }

    #[inline]
    pub unsafe fn call_object(&self) -> TaggedObject {
        CSignature::verify_params_machine_signature(self.csig);
        let entry = self.p().cast::<RawMachineAssemblerTester<TaggedObject>>().generate();
        let fn_ = GeneratedCode::<unsafe fn() -> usize>::from_address_usize_isolate(self.isolate.raw(), entry);
        TaggedObject::with_usize(fn_.call_sandboxed())
    }

    #[inline]
    pub unsafe fn call_i32(&self, args: i32) -> TaggedObject {
        CSignature::verify_params_i32(self.csig);
        let entry = self.p().cast::<RawMachineAssemblerTester<TaggedObject>>().generate();
        let fn_ = GeneratedCode::<unsafe fn(i32) -> usize>::from_address_usize_i32(self.isolate.raw(), entry);
        TaggedObject::with_usize(fn_.call_sandboxed_with_arg(args))
    }
}

impl CallHelper<Ptr<rt::c_void>> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, csig: Ptr<MachineSignature>) {
        self.m().vptr = Ptr::new(rt::table!(CALL_HELPER_VOID_PTR_VTABLE));
        self.m().csig = csig;
        self.m().isolate = isolate;
    }
}

impl CallHelper<()> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, csig: Ptr<MachineSignature>) {
        self.m().vptr = Ptr::new(rt::table!(CALL_HELPER_VOID_VTABLE));
        self.m().csig = csig;
        self.m().isolate = isolate;
    }

    #[inline]
    pub unsafe fn call_void(&self) {
        CSignature::verify_params_machine_signature(self.csig);
        let entry = self.generate();
        let fn_ = GeneratedCode::<unsafe fn()>::from_address_void(self.isolate.raw(), entry);
        fn_.call_sandboxed_void();
    }

    #[inline]
    pub unsafe fn call_with_4_args_2(
        &self,
        args: Ptr<rt::c_void>,
        args_2: Ptr<rt::c_void>,
        args_3: Ptr<rt::c_void>,
        args_4: Ptr<rt::c_void>,
    ) {
        CSignature::verify_params_void_void_machine_signature(self.csig);
        let entry = self.generate();
        let fn_ = GeneratedCode::<unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void)>::from_address_void_void_void(self.isolate.raw(), entry);
        fn_.call_sandboxed_with_4_args_void(args, args_2, args_3, args_4);
    }

    #[inline]
    pub unsafe fn call_with_3_args_2(&self, args: Ptr<rt::c_void>, args_2: Ptr<rt::c_void>, args_3: Ptr<rt::c_void>) {
        CSignature::verify_params_void_void(self.csig);
        let entry = self.generate();
        let fn_ = GeneratedCode::<unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void)>::from_address_void_void_isolate(self.isolate.raw(), entry);
        fn_.call_sandboxed_with_3_args_void(args, args_2, args_3);
    }

    #[inline]
    pub unsafe fn call_with_2_args(&self, args: Ptr<rt::c_void>, args_2: Ptr<rt::c_void>) {
        CSignature::verify_params_void_machine_signature(self.csig);
        let entry = self.generate();
        let fn_ = GeneratedCode::<unsafe fn(*mut rt::c_void, *mut rt::c_void)>::from_address_void_isolate(
            self.isolate.raw(),
            entry,
        );
        fn_.call_sandboxed_with_2_args_2(args, args_2);
    }

    #[inline]
    pub unsafe fn call_with_arg_3(&self, args: Ptr<rt::c_void>) {
        CSignature::verify_params_void(self.csig);
        let entry = self.generate();
        let fn_ = GeneratedCode::<unsafe fn(*mut rt::c_void)>::from_address_void_usize(self.isolate.raw(), entry);
        fn_.call_sandboxed_with_arg_void(args);
    }
}

pub static CALL_HELPER_BOOL_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<bool>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CallHelperVtable::<bool> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static CALL_HELPER_F64_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<f64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CallHelperVtable::<f64> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static CALL_HELPER_I32_PTR_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<Ptr<i32>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CallHelperVtable::<Ptr<i32>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            generate: |p0| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static CALL_HELPER_I32_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CallHelperVtable::<i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static CALL_HELPER_ISIZE_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<isize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CallHelperVtable::<isize> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static CALL_HELPER_I16_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<i16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CallHelperVtable::<i16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static CALL_HELPER_I8_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<i8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CallHelperVtable::<i8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static CALL_HELPER_U8_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<u8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CallHelperVtable::<u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static CALL_HELPER_U32_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<u32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CallHelperVtable::<u32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static CALL_HELPER_USIZE_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<usize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CallHelperVtable::<usize> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static CALL_HELPER_U16_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<u16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CallHelperVtable::<u16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static CALL_HELPER_OBJECT_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<TaggedObject>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CallHelperVtable::<TaggedObject> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            generate: |p0| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static CALL_HELPER_VOID_PTR_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<Ptr<rt::c_void>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CallHelperVtable::<Ptr<rt::c_void>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            generate: |p0| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static CALL_HELPER_VOID_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<()>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CallHelperVtable::<()> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

/// A call helper that calls the given code object assuming C calling convention.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeRunner {
    pub base: CallHelper<i32>,
    pub istream: Handle_2<InstructionStream>,
}

rt::derives!(CodeRunner, base: CallHelper<i32>);

impl CodeRunner {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, code: DirectHandle<Code>, csig: Ptr<MachineSignature>) {
        CallHelper::<i32>::construct(self, isolate, csig);
        self.m().vptr = Ptr::new(rt::table!(CODE_RUNNER_VTABLE));
        self.m().istream = Handle_2::with_object(code.instruction_stream(), isolate);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallHelper::<i32>::destroy(self); }

    #[inline]
    pub unsafe fn generate(&self) -> usize { self.istream.instruction_start() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeRunnerVtable {
    pub destroy: unsafe fn(*mut CodeRunner),
    pub delete: unsafe fn(*mut CodeRunner),
    pub generate: unsafe fn(*mut CodeRunner) -> usize,
}

pub static CODE_RUNNER_VTABLE: rt::Const<(rt::VTable<CodeRunnerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CodeRunnerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| unsafe { (*p0).generate() },
    },
},));
