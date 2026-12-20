// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/node-test-utils.cc, test/unittests/compiler/node-test-utils.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::vector_Matcher_Node_ptr;
use crate::lib::sstream::ostringstream;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8, string};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::kSystemPointerSize;
use crate::src::compiler::common_operator::{
    CallDescriptorOf, IfValueParameters, IfValueParametersOf, LoopExitValueRepresentationOf, ParameterIndexOf,
    PhiRepresentationOf, SelectParametersOf,
};
use crate::src::compiler::js_operator::{ContextAccess, ContextAccessOf};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::{
    LoadRepresentationOf, StackSlotRepresentation, StackSlotRepresentationOf, StoreRepresentation,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operator::{
    OpEqualTo_f32, OpEqualTo_f64, OpHash_f32, OpHash_f64, OpParameter, compiler_OpEqualTo_47585,
    compiler_OpEqualTo_686cf, compiler_OpHash_b52b5, compiler_OpHash_e91c9,
};
use crate::src::compiler::simplified_operator::{
    ElementAccess, ElementAccessOf, FieldAccess, FieldAccessOf, NumberOperationHint, NumberOperationHintOf,
    ObjectAccess, ObjectAccessOf,
};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::heap_object::HeapObject;
use crate::src::utils::boxed_float::Float64;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MakeMatcher_Node_ptr, Matcher_NumberOperationHint, Matcher_i32,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{StringMatchResultListener, unused__};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MatchResultListener, Matcher, MatcherBase, MatcherBase_Handle_HeapObject, MatcherDescriberInterface,
    MatcherInterface, Matcher_Handle_HeapObject,
};

pub unsafe fn op_eq(lhs: *const DirectHandle<HeapObject>, rhs: *const DirectHandle<HeapObject>) -> bool {
    (*lhs).is_identical_to_711::<HeapObject>(*rhs)
}

pub unsafe fn PrintMatchAndExplain_const_CallDescriptor_ptr(
    value: *const *const CallDescriptor,
    value_name: *const string,
    value_matcher: *const Matcher<*const CallDescriptor, *const CallDescriptor>,
    listener: *mut MatchResultListener,
) -> bool {
    rt::local!(value_listener, StringMatchResultListener);
    StringMatchResultListener::ctor(value_listener);
    let _value_listener = rt::guard(value_listener);
    if !MatcherBase::<*const CallDescriptor, *const CallDescriptor>::MatchAndExplain(
        value_matcher as *const MatcherBase<*const CallDescriptor, *const CallDescriptor>,
        value,
        value_listener as *mut MatchResultListener,
    ) {
        MatchResultListener::op_shl::<15>(
            MatchResultListener::op_shl_const_CallDescriptor_ptr(
                MatchResultListener::op_shl::<2>(
                    MatchResultListener::op_shl_string(
                        MatchResultListener::op_shl::<7>(listener, c"whose ".as_ptr() as *const [i8; 7]),
                        value_name,
                    ),
                    c" ".as_ptr() as *const [i8; 2],
                ),
                value,
            ),
            c" doesn't match".as_ptr() as *const [i8; 15],
        );
        if {
            rt::temp!(t_1, string);
            StringMatchResultListener::str_(t_1.p(), value_listener);
            !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), rt::EMPTY.as_ptr())
        } {
            {
                rt::temp!(t_2, string);
                MatchResultListener::op_shl_string(
                    MatchResultListener::op_shl::<3>(listener, c", ".as_ptr() as *const [i8; 3]),
                    {
                        StringMatchResultListener::str_(t_2.p(), value_listener);
                        t_2.live()
                    },
                );
            }
        }
        return false;
    }
    true
}

pub unsafe fn PrintMatchAndExplain_f64(
    value: *const f64,
    value_name: *const string,
    value_matcher: *const Matcher<f64, f64>,
    listener: *mut MatchResultListener,
) -> bool {
    rt::local!(value_listener, StringMatchResultListener);
    StringMatchResultListener::ctor(value_listener);
    let _value_listener = rt::guard(value_listener);
    if !MatcherBase::<f64, f64>::MatchAndExplain(
        value_matcher as *const MatcherBase<f64, f64>,
        value,
        value_listener as *mut MatchResultListener,
    ) {
        MatchResultListener::op_shl::<15>(
            MatchResultListener::op_shl_f64(
                MatchResultListener::op_shl::<2>(
                    MatchResultListener::op_shl_string(
                        MatchResultListener::op_shl::<7>(listener, c"whose ".as_ptr() as *const [i8; 7]),
                        value_name,
                    ),
                    c" ".as_ptr() as *const [i8; 2],
                ),
                value,
            ),
            c" doesn't match".as_ptr() as *const [i8; 15],
        );
        if {
            rt::temp!(t_1, string);
            StringMatchResultListener::str_(t_1.p(), value_listener);
            !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), rt::EMPTY.as_ptr())
        } {
            {
                rt::temp!(t_2, string);
                MatchResultListener::op_shl_string(
                    MatchResultListener::op_shl::<3>(listener, c", ".as_ptr() as *const [i8; 3]),
                    {
                        StringMatchResultListener::str_(t_2.p(), value_listener);
                        t_2.live()
                    },
                );
            }
        }
        return false;
    }
    true
}

pub unsafe fn PrintMatchAndExplain_f32(
    value: *const f32,
    value_name: *const string,
    value_matcher: *const Matcher<f32, f32>,
    listener: *mut MatchResultListener,
) -> bool {
    rt::local!(value_listener, StringMatchResultListener);
    StringMatchResultListener::ctor(value_listener);
    let _value_listener = rt::guard(value_listener);
    if !MatcherBase::<f32, f32>::MatchAndExplain(
        value_matcher as *const MatcherBase<f32, f32>,
        value,
        value_listener as *mut MatchResultListener,
    ) {
        MatchResultListener::op_shl::<15>(
            MatchResultListener::op_shl_f32(
                MatchResultListener::op_shl::<2>(
                    MatchResultListener::op_shl_string(
                        MatchResultListener::op_shl::<7>(listener, c"whose ".as_ptr() as *const [i8; 7]),
                        value_name,
                    ),
                    c" ".as_ptr() as *const [i8; 2],
                ),
                value,
            ),
            c" doesn't match".as_ptr() as *const [i8; 15],
        );
        if {
            rt::temp!(t_1, string);
            StringMatchResultListener::str_(t_1.p(), value_listener);
            !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), rt::EMPTY.as_ptr())
        } {
            {
                rt::temp!(t_2, string);
                MatchResultListener::op_shl_string(
                    MatchResultListener::op_shl::<3>(listener, c", ".as_ptr() as *const [i8; 3]),
                    {
                        StringMatchResultListener::str_(t_2.p(), value_listener);
                        t_2.live()
                    },
                );
            }
        }
        return false;
    }
    true
}

pub unsafe fn PrintMatchAndExplain_i32(
    value: *const i32,
    value_name: *const string,
    value_matcher: *const Matcher_i32,
    listener: *mut MatchResultListener,
) -> bool {
    rt::local!(value_listener, StringMatchResultListener);
    StringMatchResultListener::ctor(value_listener);
    let _value_listener = rt::guard(value_listener);
    if !MatcherBase::<i32, i32>::MatchAndExplain(
        value_matcher as *const MatcherBase<i32, i32>,
        value,
        value_listener as *mut MatchResultListener,
    ) {
        MatchResultListener::op_shl::<15>(
            MatchResultListener::op_shl_i32(
                MatchResultListener::op_shl::<2>(
                    MatchResultListener::op_shl_string(
                        MatchResultListener::op_shl::<7>(listener, c"whose ".as_ptr() as *const [i8; 7]),
                        value_name,
                    ),
                    c" ".as_ptr() as *const [i8; 2],
                ),
                value,
            ),
            c" doesn't match".as_ptr() as *const [i8; 15],
        );
        if {
            rt::temp!(t_1, string);
            StringMatchResultListener::str_(t_1.p(), value_listener);
            !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), rt::EMPTY.as_ptr())
        } {
            {
                rt::temp!(t_2, string);
                MatchResultListener::op_shl_string(
                    MatchResultListener::op_shl::<3>(listener, c", ".as_ptr() as *const [i8; 3]),
                    {
                        StringMatchResultListener::str_(t_2.p(), value_listener);
                        t_2.live()
                    },
                );
            }
        }
        return false;
    }
    true
}

pub unsafe fn PrintMatchAndExplain_isize(
    value: *const isize,
    value_name: *const string,
    value_matcher: *const Matcher<isize, isize>,
    listener: *mut MatchResultListener,
) -> bool {
    rt::local!(value_listener, StringMatchResultListener);
    StringMatchResultListener::ctor(value_listener);
    let _value_listener = rt::guard(value_listener);
    if !MatcherBase::<isize, isize>::MatchAndExplain(
        value_matcher as *const MatcherBase<isize, isize>,
        value,
        value_listener as *mut MatchResultListener,
    ) {
        MatchResultListener::op_shl::<15>(
            MatchResultListener::op_shl_isize(
                MatchResultListener::op_shl::<2>(
                    MatchResultListener::op_shl_string(
                        MatchResultListener::op_shl::<7>(listener, c"whose ".as_ptr() as *const [i8; 7]),
                        value_name,
                    ),
                    c" ".as_ptr() as *const [i8; 2],
                ),
                value,
            ),
            c" doesn't match".as_ptr() as *const [i8; 15],
        );
        if {
            rt::temp!(t_1, string);
            StringMatchResultListener::str_(t_1.p(), value_listener);
            !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), rt::EMPTY.as_ptr())
        } {
            {
                rt::temp!(t_2, string);
                MatchResultListener::op_shl_string(
                    MatchResultListener::op_shl::<3>(listener, c", ".as_ptr() as *const [i8; 3]),
                    {
                        StringMatchResultListener::str_(t_2.p(), value_listener);
                        t_2.live()
                    },
                );
            }
        }
        return false;
    }
    true
}

pub unsafe fn PrintMatchAndExplain_usize(
    value: *const usize,
    value_name: *const string,
    value_matcher: *const Matcher<usize, usize>,
    listener: *mut MatchResultListener,
) -> bool {
    rt::local!(value_listener, StringMatchResultListener);
    StringMatchResultListener::ctor(value_listener);
    let _value_listener = rt::guard(value_listener);
    if !MatcherBase::<usize, usize>::MatchAndExplain(
        value_matcher as *const MatcherBase<usize, usize>,
        value,
        value_listener as *mut MatchResultListener,
    ) {
        MatchResultListener::op_shl::<15>(
            MatchResultListener::op_shl_usize(
                MatchResultListener::op_shl::<2>(
                    MatchResultListener::op_shl_string(
                        MatchResultListener::op_shl::<7>(listener, c"whose ".as_ptr() as *const [i8; 7]),
                        value_name,
                    ),
                    c" ".as_ptr() as *const [i8; 2],
                ),
                value,
            ),
            c" doesn't match".as_ptr() as *const [i8; 15],
        );
        if {
            rt::temp!(t_1, string);
            StringMatchResultListener::str_(t_1.p(), value_listener);
            !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), rt::EMPTY.as_ptr())
        } {
            {
                rt::temp!(t_2, string);
                MatchResultListener::op_shl_string(
                    MatchResultListener::op_shl::<3>(listener, c", ".as_ptr() as *const [i8; 3]),
                    {
                        StringMatchResultListener::str_(t_2.p(), value_listener);
                        t_2.live()
                    },
                );
            }
        }
        return false;
    }
    true
}

pub unsafe fn PrintMatchAndExplain_ExternalReference(
    value: *const ExternalReference,
    value_name: *const string,
    value_matcher: *const Matcher<ExternalReference, ExternalReference>,
    listener: *mut MatchResultListener,
) -> bool {
    rt::local!(value_listener, StringMatchResultListener);
    StringMatchResultListener::ctor(value_listener);
    let _value_listener = rt::guard(value_listener);
    if !MatcherBase::<ExternalReference, ExternalReference>::MatchAndExplain(
        value_matcher as *const MatcherBase<ExternalReference, ExternalReference>,
        value,
        value_listener as *mut MatchResultListener,
    ) {
        MatchResultListener::op_shl::<15>(
            MatchResultListener::op_shl_ExternalReference(
                MatchResultListener::op_shl::<2>(
                    MatchResultListener::op_shl_string(
                        MatchResultListener::op_shl::<7>(listener, c"whose ".as_ptr() as *const [i8; 7]),
                        value_name,
                    ),
                    c" ".as_ptr() as *const [i8; 2],
                ),
                value,
            ),
            c" doesn't match".as_ptr() as *const [i8; 15],
        );
        if {
            rt::temp!(t_1, string);
            StringMatchResultListener::str_(t_1.p(), value_listener);
            !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), rt::EMPTY.as_ptr())
        } {
            {
                rt::temp!(t_2, string);
                MatchResultListener::op_shl_string(
                    MatchResultListener::op_shl::<3>(listener, c", ".as_ptr() as *const [i8; 3]),
                    {
                        StringMatchResultListener::str_(t_2.p(), value_listener);
                        t_2.live()
                    },
                );
            }
        }
        return false;
    }
    true
}

pub unsafe fn PrintMatchAndExplain_Handle_HeapObject(
    value: *const Handle<HeapObject>,
    value_name: *const string,
    value_matcher: *const Matcher_Handle_HeapObject,
    listener: *mut MatchResultListener,
) -> bool {
    rt::local!(value_listener, StringMatchResultListener);
    StringMatchResultListener::ctor(value_listener);
    let _value_listener = rt::guard(value_listener);
    if !MatcherBase_Handle_HeapObject::MatchAndExplain(
        value_matcher as *const MatcherBase_Handle_HeapObject,
        value,
        value_listener as *mut MatchResultListener,
    ) {
        MatchResultListener::op_shl::<15>(
            MatchResultListener::op_shl_Handle_HeapObject(
                MatchResultListener::op_shl::<2>(
                    MatchResultListener::op_shl_string(
                        MatchResultListener::op_shl::<7>(listener, c"whose ".as_ptr() as *const [i8; 7]),
                        value_name,
                    ),
                    c" ".as_ptr() as *const [i8; 2],
                ),
                value,
            ),
            c" doesn't match".as_ptr() as *const [i8; 15],
        );
        if {
            rt::temp!(t_1, string);
            StringMatchResultListener::str_(t_1.p(), value_listener);
            !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), rt::EMPTY.as_ptr())
        } {
            {
                rt::temp!(t_2, string);
                MatchResultListener::op_shl_string(
                    MatchResultListener::op_shl::<3>(listener, c", ".as_ptr() as *const [i8; 3]),
                    {
                        StringMatchResultListener::str_(t_2.p(), value_listener);
                        t_2.live()
                    },
                );
            }
        }
        return false;
    }
    true
}

pub unsafe fn PrintMatchAndExplain_MachineRepresentation(
    value: *const MachineRepresentation,
    value_name: *const string,
    value_matcher: *const Matcher<MachineRepresentation, MachineRepresentation>,
    listener: *mut MatchResultListener,
) -> bool {
    rt::local!(value_listener, StringMatchResultListener);
    StringMatchResultListener::ctor(value_listener);
    let _value_listener = rt::guard(value_listener);
    if !MatcherBase::<u8, u8>::MatchAndExplain(
        value_matcher as *const MatcherBase<u8, u8>,
        value,
        value_listener as *mut MatchResultListener,
    ) {
        MatchResultListener::op_shl::<15>(
            MatchResultListener::op_shl_MachineRepresentation(
                MatchResultListener::op_shl::<2>(
                    MatchResultListener::op_shl_string(
                        MatchResultListener::op_shl::<7>(listener, c"whose ".as_ptr() as *const [i8; 7]),
                        value_name,
                    ),
                    c" ".as_ptr() as *const [i8; 2],
                ),
                value,
            ),
            c" doesn't match".as_ptr() as *const [i8; 15],
        );
        if {
            rt::temp!(t_1, string);
            StringMatchResultListener::str_(t_1.p(), value_listener);
            !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), rt::EMPTY.as_ptr())
        } {
            {
                rt::temp!(t_2, string);
                MatchResultListener::op_shl_string(
                    MatchResultListener::op_shl::<3>(listener, c", ".as_ptr() as *const [i8; 3]),
                    {
                        StringMatchResultListener::str_(t_2.p(), value_listener);
                        t_2.live()
                    },
                );
            }
        }
        return false;
    }
    true
}

pub unsafe fn PrintMatchAndExplain_MachineType(
    value: *const MachineType,
    value_name: *const string,
    value_matcher: *const Matcher<MachineType, MachineType>,
    listener: *mut MatchResultListener,
) -> bool {
    rt::local!(value_listener, StringMatchResultListener);
    StringMatchResultListener::ctor(value_listener);
    let _value_listener = rt::guard(value_listener);
    if !MatcherBase::<MachineType, MachineType>::MatchAndExplain(
        value_matcher as *const MatcherBase<MachineType, MachineType>,
        value,
        value_listener as *mut MatchResultListener,
    ) {
        MatchResultListener::op_shl::<15>(
            MatchResultListener::op_shl_MachineType(
                MatchResultListener::op_shl::<2>(
                    MatchResultListener::op_shl_string(
                        MatchResultListener::op_shl::<7>(listener, c"whose ".as_ptr() as *const [i8; 7]),
                        value_name,
                    ),
                    c" ".as_ptr() as *const [i8; 2],
                ),
                value,
            ),
            c" doesn't match".as_ptr() as *const [i8; 15],
        );
        if {
            rt::temp!(t_1, string);
            StringMatchResultListener::str_(t_1.p(), value_listener);
            !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), rt::EMPTY.as_ptr())
        } {
            {
                rt::temp!(t_2, string);
                MatchResultListener::op_shl_string(
                    MatchResultListener::op_shl::<3>(listener, c", ".as_ptr() as *const [i8; 3]),
                    {
                        StringMatchResultListener::str_(t_2.p(), value_listener);
                        t_2.live()
                    },
                );
            }
        }
        return false;
    }
    true
}

pub unsafe fn PrintMatchAndExplain_ContextAccess(
    value: *const ContextAccess,
    value_name: *const string,
    value_matcher: *const Matcher<ContextAccess, ContextAccess>,
    listener: *mut MatchResultListener,
) -> bool {
    rt::local!(value_listener, StringMatchResultListener);
    StringMatchResultListener::ctor(value_listener);
    let _value_listener = rt::guard(value_listener);
    if !MatcherBase::<ContextAccess, ContextAccess>::MatchAndExplain(
        value_matcher as *const MatcherBase<ContextAccess, ContextAccess>,
        value,
        value_listener as *mut MatchResultListener,
    ) {
        MatchResultListener::op_shl::<15>(
            MatchResultListener::op_shl_ContextAccess(
                MatchResultListener::op_shl::<2>(
                    MatchResultListener::op_shl_string(
                        MatchResultListener::op_shl::<7>(listener, c"whose ".as_ptr() as *const [i8; 7]),
                        value_name,
                    ),
                    c" ".as_ptr() as *const [i8; 2],
                ),
                value,
            ),
            c" doesn't match".as_ptr() as *const [i8; 15],
        );
        if {
            rt::temp!(t_1, string);
            StringMatchResultListener::str_(t_1.p(), value_listener);
            !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), rt::EMPTY.as_ptr())
        } {
            {
                rt::temp!(t_2, string);
                MatchResultListener::op_shl_string(
                    MatchResultListener::op_shl::<3>(listener, c", ".as_ptr() as *const [i8; 3]),
                    {
                        StringMatchResultListener::str_(t_2.p(), value_listener);
                        t_2.live()
                    },
                );
            }
        }
        return false;
    }
    true
}

pub unsafe fn PrintMatchAndExplain_ElementAccess(
    value: *const ElementAccess,
    value_name: *const string,
    value_matcher: *const Matcher<ElementAccess, ElementAccess>,
    listener: *mut MatchResultListener,
) -> bool {
    rt::local!(value_listener, StringMatchResultListener);
    StringMatchResultListener::ctor(value_listener);
    let _value_listener = rt::guard(value_listener);
    if !MatcherBase::<ElementAccess, ElementAccess>::MatchAndExplain(
        value_matcher as *const MatcherBase<ElementAccess, ElementAccess>,
        value,
        value_listener as *mut MatchResultListener,
    ) {
        MatchResultListener::op_shl::<15>(
            MatchResultListener::op_shl_ElementAccess(
                MatchResultListener::op_shl::<2>(
                    MatchResultListener::op_shl_string(
                        MatchResultListener::op_shl::<7>(listener, c"whose ".as_ptr() as *const [i8; 7]),
                        value_name,
                    ),
                    c" ".as_ptr() as *const [i8; 2],
                ),
                value,
            ),
            c" doesn't match".as_ptr() as *const [i8; 15],
        );
        if {
            rt::temp!(t_1, string);
            StringMatchResultListener::str_(t_1.p(), value_listener);
            !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), rt::EMPTY.as_ptr())
        } {
            {
                rt::temp!(t_2, string);
                MatchResultListener::op_shl_string(
                    MatchResultListener::op_shl::<3>(listener, c", ".as_ptr() as *const [i8; 3]),
                    {
                        StringMatchResultListener::str_(t_2.p(), value_listener);
                        t_2.live()
                    },
                );
            }
        }
        return false;
    }
    true
}

pub unsafe fn PrintMatchAndExplain_FieldAccess(
    value: *const FieldAccess,
    value_name: *const string,
    value_matcher: *const Matcher<FieldAccess, FieldAccess>,
    listener: *mut MatchResultListener,
) -> bool {
    rt::local!(value_listener, StringMatchResultListener);
    StringMatchResultListener::ctor(value_listener);
    let _value_listener = rt::guard(value_listener);
    if !MatcherBase::<FieldAccess, FieldAccess>::MatchAndExplain(
        value_matcher as *const MatcherBase<FieldAccess, FieldAccess>,
        value,
        value_listener as *mut MatchResultListener,
    ) {
        MatchResultListener::op_shl::<15>(
            MatchResultListener::op_shl_FieldAccess(
                MatchResultListener::op_shl::<2>(
                    MatchResultListener::op_shl_string(
                        MatchResultListener::op_shl::<7>(listener, c"whose ".as_ptr() as *const [i8; 7]),
                        value_name,
                    ),
                    c" ".as_ptr() as *const [i8; 2],
                ),
                value,
            ),
            c" doesn't match".as_ptr() as *const [i8; 15],
        );
        if {
            rt::temp!(t_1, string);
            StringMatchResultListener::str_(t_1.p(), value_listener);
            !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), rt::EMPTY.as_ptr())
        } {
            {
                rt::temp!(t_2, string);
                MatchResultListener::op_shl_string(
                    MatchResultListener::op_shl::<3>(listener, c", ".as_ptr() as *const [i8; 3]),
                    {
                        StringMatchResultListener::str_(t_2.p(), value_listener);
                        t_2.live()
                    },
                );
            }
        }
        return false;
    }
    true
}

pub unsafe fn PrintMatchAndExplain_IfValueParameters(
    value: *const IfValueParameters,
    value_name: *const string,
    value_matcher: *const Matcher<IfValueParameters, IfValueParameters>,
    listener: *mut MatchResultListener,
) -> bool {
    rt::local!(value_listener, StringMatchResultListener);
    StringMatchResultListener::ctor(value_listener);
    let _value_listener = rt::guard(value_listener);
    if !MatcherBase::<IfValueParameters, IfValueParameters>::MatchAndExplain(
        value_matcher as *const MatcherBase<IfValueParameters, IfValueParameters>,
        value,
        value_listener as *mut MatchResultListener,
    ) {
        MatchResultListener::op_shl::<15>(
            MatchResultListener::op_shl_IfValueParameters(
                MatchResultListener::op_shl::<2>(
                    MatchResultListener::op_shl_string(
                        MatchResultListener::op_shl::<7>(listener, c"whose ".as_ptr() as *const [i8; 7]),
                        value_name,
                    ),
                    c" ".as_ptr() as *const [i8; 2],
                ),
                value,
            ),
            c" doesn't match".as_ptr() as *const [i8; 15],
        );
        if {
            rt::temp!(t_1, string);
            StringMatchResultListener::str_(t_1.p(), value_listener);
            !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), rt::EMPTY.as_ptr())
        } {
            {
                rt::temp!(t_2, string);
                MatchResultListener::op_shl_string(
                    MatchResultListener::op_shl::<3>(listener, c", ".as_ptr() as *const [i8; 3]),
                    {
                        StringMatchResultListener::str_(t_2.p(), value_listener);
                        t_2.live()
                    },
                );
            }
        }
        return false;
    }
    true
}

pub unsafe fn PrintMatchAndExplain_Node_ptr(
    value: *const *mut Node,
    value_name: *const string,
    value_matcher: *const Matcher<*mut Node, *mut Node>,
    listener: *mut MatchResultListener,
) -> bool {
    rt::local!(value_listener, StringMatchResultListener);
    StringMatchResultListener::ctor(value_listener);
    let _value_listener = rt::guard(value_listener);
    if !MatcherBase::<*mut Node, *mut Node>::MatchAndExplain(
        value_matcher as *const MatcherBase<*mut Node, *mut Node>,
        value,
        value_listener as *mut MatchResultListener,
    ) {
        MatchResultListener::op_shl::<15>(
            MatchResultListener::op_shl_Node_ptr(
                MatchResultListener::op_shl::<2>(
                    MatchResultListener::op_shl_string(
                        MatchResultListener::op_shl::<7>(listener, c"whose ".as_ptr() as *const [i8; 7]),
                        value_name,
                    ),
                    c" ".as_ptr() as *const [i8; 2],
                ),
                value,
            ),
            c" doesn't match".as_ptr() as *const [i8; 15],
        );
        if {
            rt::temp!(t_1, string);
            StringMatchResultListener::str_(t_1.p(), value_listener);
            !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), rt::EMPTY.as_ptr())
        } {
            {
                rt::temp!(t_2, string);
                MatchResultListener::op_shl_string(
                    MatchResultListener::op_shl::<3>(listener, c", ".as_ptr() as *const [i8; 3]),
                    {
                        StringMatchResultListener::str_(t_2.p(), value_listener);
                        t_2.live()
                    },
                );
            }
        }
        return false;
    }
    true
}

pub unsafe fn PrintMatchAndExplain_NumberOperationHint(
    value: *const NumberOperationHint,
    value_name: *const string,
    value_matcher: *const Matcher_NumberOperationHint,
    listener: *mut MatchResultListener,
) -> bool {
    rt::local!(value_listener, StringMatchResultListener);
    StringMatchResultListener::ctor(value_listener);
    let _value_listener = rt::guard(value_listener);
    if !MatcherBase::<u8, u8>::MatchAndExplain(
        value_matcher as *const MatcherBase<u8, u8>,
        value,
        value_listener as *mut MatchResultListener,
    ) {
        MatchResultListener::op_shl::<15>(
            MatchResultListener::op_shl_NumberOperationHint(
                MatchResultListener::op_shl::<2>(
                    MatchResultListener::op_shl_string(
                        MatchResultListener::op_shl::<7>(listener, c"whose ".as_ptr() as *const [i8; 7]),
                        value_name,
                    ),
                    c" ".as_ptr() as *const [i8; 2],
                ),
                value,
            ),
            c" doesn't match".as_ptr() as *const [i8; 15],
        );
        if {
            rt::temp!(t_1, string);
            StringMatchResultListener::str_(t_1.p(), value_listener);
            !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), rt::EMPTY.as_ptr())
        } {
            {
                rt::temp!(t_2, string);
                MatchResultListener::op_shl_string(
                    MatchResultListener::op_shl::<3>(listener, c", ".as_ptr() as *const [i8; 3]),
                    {
                        StringMatchResultListener::str_(t_2.p(), value_listener);
                        t_2.live()
                    },
                );
            }
        }
        return false;
    }
    true
}

pub unsafe fn PrintMatchAndExplain_ObjectAccess(
    value: *const ObjectAccess,
    value_name: *const string,
    value_matcher: *const Matcher<ObjectAccess, ObjectAccess>,
    listener: *mut MatchResultListener,
) -> bool {
    rt::local!(value_listener, StringMatchResultListener);
    StringMatchResultListener::ctor(value_listener);
    let _value_listener = rt::guard(value_listener);
    if !MatcherBase::<ObjectAccess, ObjectAccess>::MatchAndExplain(
        value_matcher as *const MatcherBase<ObjectAccess, ObjectAccess>,
        value,
        value_listener as *mut MatchResultListener,
    ) {
        MatchResultListener::op_shl::<15>(
            MatchResultListener::op_shl_ObjectAccess(
                MatchResultListener::op_shl::<2>(
                    MatchResultListener::op_shl_string(
                        MatchResultListener::op_shl::<7>(listener, c"whose ".as_ptr() as *const [i8; 7]),
                        value_name,
                    ),
                    c" ".as_ptr() as *const [i8; 2],
                ),
                value,
            ),
            c" doesn't match".as_ptr() as *const [i8; 15],
        );
        if {
            rt::temp!(t_1, string);
            StringMatchResultListener::str_(t_1.p(), value_listener);
            !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), rt::EMPTY.as_ptr())
        } {
            {
                rt::temp!(t_2, string);
                MatchResultListener::op_shl_string(
                    MatchResultListener::op_shl::<3>(listener, c", ".as_ptr() as *const [i8; 3]),
                    {
                        StringMatchResultListener::str_(t_2.p(), value_listener);
                        t_2.live()
                    },
                );
            }
        }
        return false;
    }
    true
}

pub unsafe fn PrintMatchAndExplain_StackSlotRepresentation(
    value: *const StackSlotRepresentation,
    value_name: *const string,
    value_matcher: *const Matcher<StackSlotRepresentation, StackSlotRepresentation>,
    listener: *mut MatchResultListener,
) -> bool {
    rt::local!(value_listener, StringMatchResultListener);
    StringMatchResultListener::ctor(value_listener);
    let _value_listener = rt::guard(value_listener);
    if !MatcherBase::<StackSlotRepresentation, StackSlotRepresentation>::MatchAndExplain(
        value_matcher as *const MatcherBase<StackSlotRepresentation, StackSlotRepresentation>,
        value,
        value_listener as *mut MatchResultListener,
    ) {
        MatchResultListener::op_shl::<15>(
            MatchResultListener::op_shl_StackSlotRepresentation(
                MatchResultListener::op_shl::<2>(
                    MatchResultListener::op_shl_string(
                        MatchResultListener::op_shl::<7>(listener, c"whose ".as_ptr() as *const [i8; 7]),
                        value_name,
                    ),
                    c" ".as_ptr() as *const [i8; 2],
                ),
                value,
            ),
            c" doesn't match".as_ptr() as *const [i8; 15],
        );
        if {
            rt::temp!(t_1, string);
            StringMatchResultListener::str_(t_1.p(), value_listener);
            !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), rt::EMPTY.as_ptr())
        } {
            {
                rt::temp!(t_2, string);
                MatchResultListener::op_shl_string(
                    MatchResultListener::op_shl::<3>(listener, c", ".as_ptr() as *const [i8; 3]),
                    {
                        StringMatchResultListener::str_(t_2.p(), value_listener);
                        t_2.live()
                    },
                );
            }
        }
        return false;
    }
    true
}

pub unsafe fn PrintMatchAndExplain_StoreRepresentation(
    value: *const StoreRepresentation,
    value_name: *const string,
    value_matcher: *const Matcher<StoreRepresentation, StoreRepresentation>,
    listener: *mut MatchResultListener,
) -> bool {
    rt::local!(value_listener, StringMatchResultListener);
    StringMatchResultListener::ctor(value_listener);
    let _value_listener = rt::guard(value_listener);
    if !MatcherBase::<StoreRepresentation, StoreRepresentation>::MatchAndExplain(
        value_matcher as *const MatcherBase<StoreRepresentation, StoreRepresentation>,
        value,
        value_listener as *mut MatchResultListener,
    ) {
        MatchResultListener::op_shl::<15>(
            MatchResultListener::op_shl_StoreRepresentation(
                MatchResultListener::op_shl::<2>(
                    MatchResultListener::op_shl_string(
                        MatchResultListener::op_shl::<7>(listener, c"whose ".as_ptr() as *const [i8; 7]),
                        value_name,
                    ),
                    c" ".as_ptr() as *const [i8; 2],
                ),
                value,
            ),
            c" doesn't match".as_ptr() as *const [i8; 15],
        );
        if {
            rt::temp!(t_1, string);
            StringMatchResultListener::str_(t_1.p(), value_listener);
            !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), rt::EMPTY.as_ptr())
        } {
            {
                rt::temp!(t_2, string);
                MatchResultListener::op_shl_string(
                    MatchResultListener::op_shl::<3>(listener, c", ".as_ptr() as *const [i8; 3]),
                    {
                        StringMatchResultListener::str_(t_2.p(), value_listener);
                        t_2.live()
                    },
                );
            }
        }
        return false;
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestNodeMatcher {
    pub base: MatcherInterface<*mut Node>,
    pub opcode_: IrOpcode_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestNodeMatcher_vtable {
    pub destroy: unsafe fn(*mut TestNodeMatcher),
    pub delete: unsafe fn(*mut TestNodeMatcher),
    pub DescribeTo: unsafe fn(*const TestNodeMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const TestNodeMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const TestNodeMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static TestNodeMatcher_VTABLE: rt::Const<(rt::VTable<TestNodeMatcher_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestNodeMatcher_vtable {
        destroy: TestNodeMatcher::dtor,
        delete: |p0| unsafe {
            TestNodeMatcher::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: TestNodeMatcher::DescribeTo,
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: TestNodeMatcher::MatchAndExplain,
    },
},));

impl TestNodeMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MatcherInterface::<*mut Node>::testing_dtor_5905b(this as *mut MatcherInterface<*mut Node>);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcode_Value) -> Self {
        let mut this = Self { base: MatcherInterface::<*mut Node>::testing_new_71ab3(), opcode_: opcode };
        this.base.base.vptr = &raw const TestNodeMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"is a ".as_ptr()),
                IrOpcode::Mnemonic((*this).opcode_),
            ),
            c" node".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        if node.is_null() {
            MatchResultListener::op_shl::<14>(listener, c"which is NULL".as_ptr() as *const [i8; 14]);
            return false;
        }
        if Node::opcode(node) != (*this).opcode_ {
            MatchResultListener::op_shl_const_i8_ptr(
                MatchResultListener::op_shl::<23>(
                    MatchResultListener::op_shl_const_i8_ptr(
                        MatchResultListener::op_shl::<17>(listener, c"whose opcode is ".as_ptr() as *const [i8; 17]),
                        &IrOpcode::Mnemonic(Node::opcode(node)),
                    ),
                    c" but should have been ".as_ptr() as *const [i8; 23],
                ),
                &IrOpcode::Mnemonic((*this).opcode_),
            );
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsBranchMatcher {
    pub base: TestNodeMatcher,
    pub value_matcher_: Matcher<*mut Node, *mut Node>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsBranchMatcher_vtable {
    pub destroy: unsafe fn(*mut IsBranchMatcher),
    pub delete: unsafe fn(*mut IsBranchMatcher),
    pub DescribeTo: unsafe fn(*const IsBranchMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsBranchMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsBranchMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsBranchMatcher_VTABLE: rt::Const<(rt::VTable<IsBranchMatcher_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsBranchMatcher_vtable {
        destroy: IsBranchMatcher::dtor,
        delete: |p0| unsafe {
            IsBranchMatcher::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: IsBranchMatcher::DescribeTo,
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: IsBranchMatcher::MatchAndExplain,
    },
},));

impl IsBranchMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).value_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        value_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcode::kBranch),
            value_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(value_matcher),
            control_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IsBranchMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose value (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).value_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 0),
                {
                    string::ctor_0(t_1.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).value_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetControlInput(node, 0),
                {
                    string::ctor_0(t_2.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).control_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoopExitValueMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher_: Matcher<MachineRepresentation, MachineRepresentation>,
    pub value_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoopExitValueMatcher_vtable {
    pub destroy: unsafe fn(*mut IsLoopExitValueMatcher),
    pub delete: unsafe fn(*mut IsLoopExitValueMatcher),
    pub DescribeTo: unsafe fn(*const IsLoopExitValueMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsLoopExitValueMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsLoopExitValueMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsLoopExitValueMatcher_VTABLE: rt::Const<(rt::VTable<IsLoopExitValueMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsLoopExitValueMatcher_vtable {
            destroy: IsLoopExitValueMatcher::dtor,
            delete: |p0| unsafe {
                IsLoopExitValueMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsLoopExitValueMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsLoopExitValueMatcher::MatchAndExplain,
        },
    },));

impl IsLoopExitValueMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).value_matcher_);
        Matcher::<MachineRepresentation, MachineRepresentation>::testing_dtor_f0842(&raw mut (*this).rep_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        rep_matcher: *const Matcher<MachineRepresentation, MachineRepresentation>,
        value_matcher: *const Matcher<*mut Node, *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcode::kLoopExitValue),
            rep_matcher_:
                Matcher::<MachineRepresentation, MachineRepresentation>::new_Matcher_MachineRepresentation_ref(
                    rep_matcher,
                ),
            value_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(value_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IsLoopExitValueMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c") whose rep (".as_ptr());
        MatcherBase::<u8, u8>::internal_DescribeTo_ostream_ptr_const_08f95(&raw const (*this).rep_matcher_.base, os);
        op_shl_char_traits_i8_i8_ptr(os, c" and value (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).value_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_MachineRepresentation(
                &LoopExitValueRepresentationOf(Node::op(node)),
                {
                    string::ctor_0(t_1.p(), c"representation".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).rep_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 0),
                {
                    string::ctor_0(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).value_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsSwitchMatcher {
    pub base: TestNodeMatcher,
    pub value_matcher_: Matcher<*mut Node, *mut Node>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsSwitchMatcher_vtable {
    pub destroy: unsafe fn(*mut IsSwitchMatcher),
    pub delete: unsafe fn(*mut IsSwitchMatcher),
    pub DescribeTo: unsafe fn(*const IsSwitchMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsSwitchMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsSwitchMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsSwitchMatcher_VTABLE: rt::Const<(rt::VTable<IsSwitchMatcher_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsSwitchMatcher_vtable {
        destroy: IsSwitchMatcher::dtor,
        delete: |p0| unsafe {
            IsSwitchMatcher::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: IsSwitchMatcher::DescribeTo,
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: IsSwitchMatcher::MatchAndExplain,
    },
},));

impl IsSwitchMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).value_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        value_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcode::kSwitch),
            value_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(value_matcher),
            control_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IsSwitchMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose value (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).value_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 0),
                {
                    string::ctor_0(t_1.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).value_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetControlInput(node, 0),
                {
                    string::ctor_0(t_2.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).control_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsIfValueMatcher {
    pub base: TestNodeMatcher,
    pub value_matcher_: Matcher<IfValueParameters, IfValueParameters>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsIfValueMatcher_vtable {
    pub destroy: unsafe fn(*mut IsIfValueMatcher),
    pub delete: unsafe fn(*mut IsIfValueMatcher),
    pub DescribeTo: unsafe fn(*const IsIfValueMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsIfValueMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsIfValueMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsIfValueMatcher_VTABLE: rt::Const<(rt::VTable<IsIfValueMatcher_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsIfValueMatcher_vtable {
        destroy: IsIfValueMatcher::dtor,
        delete: |p0| unsafe {
            IsIfValueMatcher::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: IsIfValueMatcher::DescribeTo,
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: IsIfValueMatcher::MatchAndExplain,
    },
},));

impl IsIfValueMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<IfValueParameters, IfValueParameters>::testing_dtor_8e66d(&raw mut (*this).value_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        value_matcher: *const Matcher<IfValueParameters, IfValueParameters>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcode::kIfValue),
            value_matcher_: Matcher::<IfValueParameters, IfValueParameters>::new_Matcher_IfValueParameters_ref(
                value_matcher,
            ),
            control_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IsIfValueMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose value (".as_ptr());
        MatcherBase::<IfValueParameters, IfValueParameters>::internal_DescribeTo_ostream_ptr_const_478ca(
            &raw const (*this).value_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_IfValueParameters(
                IfValueParametersOf(Node::op(node)),
                {
                    string::ctor_0(t_1.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).value_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetControlInput(node, 0),
                {
                    string::ctor_0(t_2.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).control_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsControl1Matcher {
    pub base: TestNodeMatcher,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsControl1Matcher_vtable {
    pub destroy: unsafe fn(*mut IsControl1Matcher),
    pub delete: unsafe fn(*mut IsControl1Matcher),
    pub DescribeTo: unsafe fn(*const IsControl1Matcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsControl1Matcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsControl1Matcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsControl1Matcher_VTABLE: rt::Const<(rt::VTable<IsControl1Matcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsControl1Matcher_vtable {
            destroy: IsControl1Matcher::dtor,
            delete: |p0| unsafe {
                IsControl1Matcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsControl1Matcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsControl1Matcher::MatchAndExplain,
        },
    },));

impl IsControl1Matcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcode_Value, control_matcher: *const Matcher<*mut Node, *mut Node>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            control_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IsControl1Matcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose control (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetControlInput(node, 0),
                {
                    string::ctor_0(t_1.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).control_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsControl2Matcher {
    pub base: TestNodeMatcher,
    pub control0_matcher_: Matcher<*mut Node, *mut Node>,
    pub control1_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsControl2Matcher_vtable {
    pub destroy: unsafe fn(*mut IsControl2Matcher),
    pub delete: unsafe fn(*mut IsControl2Matcher),
    pub DescribeTo: unsafe fn(*const IsControl2Matcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsControl2Matcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsControl2Matcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsControl2Matcher_VTABLE: rt::Const<(rt::VTable<IsControl2Matcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsControl2Matcher_vtable {
            destroy: IsControl2Matcher::dtor,
            delete: |p0| unsafe {
                IsControl2Matcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsControl2Matcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsControl2Matcher::MatchAndExplain,
        },
    },));

impl IsControl2Matcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control1_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control0_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        opcode: IrOpcode_Value,
        control0_matcher: *const Matcher<*mut Node, *mut Node>,
        control1_matcher: *const Matcher<*mut Node, *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            control0_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(
                control0_matcher,
            ),
            control1_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(
                control1_matcher,
            ),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IsControl2Matcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose control0 (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control0_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control1 (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control1_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetControlInput(node, 0),
                {
                    string::ctor_0(t_1.p(), c"control0".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).control0_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetControlInput(node, 1),
                {
                    string::ctor_0(t_2.p(), c"control1".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).control1_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsControl3Matcher {
    pub base: TestNodeMatcher,
    pub control0_matcher_: Matcher<*mut Node, *mut Node>,
    pub control1_matcher_: Matcher<*mut Node, *mut Node>,
    pub control2_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsControl3Matcher_vtable {
    pub destroy: unsafe fn(*mut IsControl3Matcher),
    pub delete: unsafe fn(*mut IsControl3Matcher),
    pub DescribeTo: unsafe fn(*const IsControl3Matcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsControl3Matcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsControl3Matcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsControl3Matcher_VTABLE: rt::Const<(rt::VTable<IsControl3Matcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsControl3Matcher_vtable {
            destroy: IsControl3Matcher::dtor,
            delete: |p0| unsafe {
                IsControl3Matcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsControl3Matcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsControl3Matcher::MatchAndExplain,
        },
    },));

impl IsControl3Matcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control2_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control1_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control0_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        opcode: IrOpcode_Value,
        control0_matcher: *const Matcher<*mut Node, *mut Node>,
        control1_matcher: *const Matcher<*mut Node, *mut Node>,
        control2_matcher: *const Matcher<*mut Node, *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            control0_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(
                control0_matcher,
            ),
            control1_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(
                control1_matcher,
            ),
            control2_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(
                control2_matcher,
            ),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IsControl3Matcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose control0 (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control0_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control1 (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control1_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control2 (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control2_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetControlInput(node, 0),
                {
                    string::ctor_0(t_1.p(), c"control0".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).control0_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetControlInput(node, 1),
                {
                    string::ctor_0(t_2.p(), c"control1".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).control1_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetControlInput(node, 2),
                {
                    string::ctor_0(t_3.p(), c"control2".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).control2_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsBeginRegionMatcher {
    pub base: TestNodeMatcher,
    pub effect_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsBeginRegionMatcher_vtable {
    pub destroy: unsafe fn(*mut IsBeginRegionMatcher),
    pub delete: unsafe fn(*mut IsBeginRegionMatcher),
    pub DescribeTo: unsafe fn(*const IsBeginRegionMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsBeginRegionMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsBeginRegionMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsBeginRegionMatcher_VTABLE: rt::Const<(rt::VTable<IsBeginRegionMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsBeginRegionMatcher_vtable {
            destroy: IsBeginRegionMatcher::dtor,
            delete: |p0| unsafe {
                IsBeginRegionMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsBeginRegionMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsBeginRegionMatcher::MatchAndExplain,
        },
    },));

impl IsBeginRegionMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).effect_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(effect_matcher: *const Matcher<*mut Node, *mut Node>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcode::kBeginRegion),
            effect_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(effect_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IsBeginRegionMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose effect (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).effect_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetEffectInput(node, 0),
                {
                    string::ctor_0(t_1.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).effect_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsFinishRegionMatcher {
    pub base: TestNodeMatcher,
    pub value_matcher_: Matcher<*mut Node, *mut Node>,
    pub effect_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsFinishRegionMatcher_vtable {
    pub destroy: unsafe fn(*mut IsFinishRegionMatcher),
    pub delete: unsafe fn(*mut IsFinishRegionMatcher),
    pub DescribeTo: unsafe fn(*const IsFinishRegionMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsFinishRegionMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsFinishRegionMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsFinishRegionMatcher_VTABLE: rt::Const<(rt::VTable<IsFinishRegionMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsFinishRegionMatcher_vtable {
            destroy: IsFinishRegionMatcher::dtor,
            delete: |p0| unsafe {
                IsFinishRegionMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsFinishRegionMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsFinishRegionMatcher::MatchAndExplain,
        },
    },));

impl IsFinishRegionMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).effect_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).value_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        value_matcher: *const Matcher<*mut Node, *mut Node>,
        effect_matcher: *const Matcher<*mut Node, *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcode::kFinishRegion),
            value_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(value_matcher),
            effect_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(effect_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IsFinishRegionMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose value (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).value_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and effect (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).effect_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 0),
                {
                    string::ctor_0(t_1.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).value_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetEffectInput(node, 0),
                {
                    string::ctor_0(t_2.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).effect_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsReturnMatcher {
    pub base: TestNodeMatcher,
    pub value_matcher_: Matcher<*mut Node, *mut Node>,
    pub value2_matcher_: Matcher<*mut Node, *mut Node>,
    pub effect_matcher_: Matcher<*mut Node, *mut Node>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
    pub has_second_return_value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsReturnMatcher_vtable {
    pub destroy: unsafe fn(*mut IsReturnMatcher),
    pub delete: unsafe fn(*mut IsReturnMatcher),
    pub DescribeTo: unsafe fn(*const IsReturnMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsReturnMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsReturnMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsReturnMatcher_VTABLE: rt::Const<(rt::VTable<IsReturnMatcher_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsReturnMatcher_vtable {
        destroy: IsReturnMatcher::dtor,
        delete: |p0| unsafe {
            IsReturnMatcher::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: IsReturnMatcher::DescribeTo,
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: IsReturnMatcher::MatchAndExplain,
    },
},));

impl IsReturnMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).effect_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).value2_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).value_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        value_matcher: *const Matcher<*mut Node, *mut Node>,
        effect_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcode::kReturn);
        *(this as *mut *const rt::Table) = &raw const IsReturnMatcher_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(value_matcher);
        Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(
            &raw mut (*this).value2_matcher_,
            unused__.p(),
        );
        (*this).effect_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(effect_matcher);
        (*this).control_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher);
        (*this).has_second_return_value_ = false;
    }

    #[inline]
    pub unsafe fn new(
        value_matcher: *const Matcher<*mut Node, *mut Node>,
        value2_matcher: *const Matcher<*mut Node, *mut Node>,
        effect_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcode::kReturn),
            value_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(value_matcher),
            value2_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(value2_matcher),
            effect_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(effect_matcher),
            control_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher),
            has_second_return_value_: true,
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IsReturnMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose value (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).value_matcher_.base,
            os,
        );
        if (*this).has_second_return_value_ {
            op_shl_char_traits_i8_i8_ptr(os, c") and second value (".as_ptr());
            MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
                &raw const (*this).value2_matcher_.base,
                os,
            );
        }
        op_shl_char_traits_i8_i8_ptr(os, c") and effect (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).effect_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 1),
                {
                    string::ctor_0(t_1.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).value_matcher_,
                listener,
            )
            && (!(*this).has_second_return_value_
                || PrintMatchAndExplain_Node_ptr(
                    &NodeProperties::GetValueInput(node, 2),
                    {
                        string::ctor_0(t_2.p(), c"value2".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    &raw const (*this).value2_matcher_,
                    listener,
                ))
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetEffectInput(node, 0),
                {
                    string::ctor_0(t_3.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).effect_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetControlInput(node, 0),
                {
                    string::ctor_0(t_4.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).control_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTerminateMatcher {
    pub base: TestNodeMatcher,
    pub effect_matcher_: Matcher<*mut Node, *mut Node>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTerminateMatcher_vtable {
    pub destroy: unsafe fn(*mut IsTerminateMatcher),
    pub delete: unsafe fn(*mut IsTerminateMatcher),
    pub DescribeTo: unsafe fn(*const IsTerminateMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsTerminateMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsTerminateMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsTerminateMatcher_VTABLE: rt::Const<(rt::VTable<IsTerminateMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsTerminateMatcher_vtable {
            destroy: IsTerminateMatcher::dtor,
            delete: |p0| unsafe {
                IsTerminateMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsTerminateMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsTerminateMatcher::MatchAndExplain,
        },
    },));

impl IsTerminateMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).effect_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        effect_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcode::kTerminate),
            effect_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(effect_matcher),
            control_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IsTerminateMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose effect (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).effect_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetEffectInput(node, 0),
                {
                    string::ctor_0(t_1.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).effect_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetControlInput(node, 0),
                {
                    string::ctor_0(t_2.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).control_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTypeGuardMatcher {
    pub base: TestNodeMatcher,
    pub value_matcher_: Matcher<*mut Node, *mut Node>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTypeGuardMatcher_vtable {
    pub destroy: unsafe fn(*mut IsTypeGuardMatcher),
    pub delete: unsafe fn(*mut IsTypeGuardMatcher),
    pub DescribeTo: unsafe fn(*const IsTypeGuardMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsTypeGuardMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsTypeGuardMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsTypeGuardMatcher_VTABLE: rt::Const<(rt::VTable<IsTypeGuardMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsTypeGuardMatcher_vtable {
            destroy: IsTypeGuardMatcher::dtor,
            delete: |p0| unsafe {
                IsTypeGuardMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsTypeGuardMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsTypeGuardMatcher::MatchAndExplain,
        },
    },));

impl IsTypeGuardMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).value_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        value_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcode::kTypeGuard),
            value_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(value_matcher),
            control_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IsTypeGuardMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose value (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).value_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 0),
                {
                    string::ctor_0(t_1.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).value_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetControlInput(node, 0),
                {
                    string::ctor_0(t_2.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).control_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsConstantMatcher<T, U> {
    pub base: TestNodeMatcher,
    pub value_matcher_: U,
    pub _of: std::marker::PhantomData<T>,
}

pub type IsConstantMatcher_f64 = IsConstantMatcher<f64, Matcher<f64, f64>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsConstantMatcher_vtable<T, U> {
    pub destroy: unsafe fn(*mut IsConstantMatcher<T, U>),
    pub delete: unsafe fn(*mut IsConstantMatcher<T, U>),
    pub DescribeTo: unsafe fn(*const IsConstantMatcher<T, U>, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsConstantMatcher<T, U>, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsConstantMatcher<T, U>, *mut Node, *mut MatchResultListener) -> bool,
    pub _of: std::marker::PhantomData<T>,
}

pub type IsConstantMatcher_f64_vtable = IsConstantMatcher_vtable<f64, Matcher<f64, f64>>;

pub static IsConstantMatcher_f64_VTABLE: rt::Const<(rt::VTable<IsConstantMatcher_f64_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsConstantMatcher_f64_vtable {
            destroy: IsConstantMatcher_f64::local_dtor_2ecd6,
            delete: |p0| unsafe {
                IsConstantMatcher_f64::local_dtor_2ecd6(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsConstantMatcher_f64::local_DescribeTo_ostream_ptr_const_84b54,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsConstantMatcher_f64::local_MatchAndExplain_Node_ptr_MatchResultListener_ptr_const_c3c4a,
            _of: std::marker::PhantomData,
        },
    },));

impl IsConstantMatcher_f64 {
    #[inline]
    pub unsafe fn local_dtor_2ecd6(this: *mut Self) {
        Matcher::<f64, f64>::testing_dtor_bd852(&raw mut (*this).value_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new_Matcher_f64_ref(opcode: IrOpcode_Value, value_matcher: *const Matcher<f64, f64>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher_: Matcher::<f64, f64>::testing_new_Matcher_f64_ref_5f21a(value_matcher),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IsConstantMatcher_f64_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn local_DescribeTo_ostream_ptr_const_84b54(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose value (".as_ptr());
        MatcherBase::<f64, f64>::internal_DescribeTo_ostream_ptr_const_e98bfb8c1ac2199f(
            &raw const (*this).value_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn local_MatchAndExplain_Node_ptr_MatchResultListener_ptr_const_c3c4a(
        this: *const Self,
        node: *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        rt::temp!(t_1, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_f64(
                OpParameter::<f64, OpEqualTo_f64, OpHash_f64>(Node::op(node)),
                {
                    string::ctor_0(t_1.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).value_matcher_,
                listener,
            )
    }
}

pub type IsConstantMatcher_f32 = IsConstantMatcher<f32, Matcher<f32, f32>>;

pub type IsConstantMatcher_f32_vtable = IsConstantMatcher_vtable<f32, Matcher<f32, f32>>;

pub static IsConstantMatcher_f32_VTABLE: rt::Const<(rt::VTable<IsConstantMatcher_f32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsConstantMatcher_f32_vtable {
            destroy: IsConstantMatcher_f32::local_dtor_1d253,
            delete: |p0| unsafe {
                IsConstantMatcher_f32::local_dtor_1d253(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsConstantMatcher_f32::local_DescribeTo_ostream_ptr_const_fbc9b,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsConstantMatcher_f32::local_MatchAndExplain_Node_ptr_MatchResultListener_ptr_const_42a08,
            _of: std::marker::PhantomData,
        },
    },));

impl IsConstantMatcher_f32 {
    #[inline]
    pub unsafe fn local_dtor_1d253(this: *mut Self) {
        Matcher::<f32, f32>::testing_dtor_2ee0a(&raw mut (*this).value_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcode_Value, value_matcher: *const Matcher<f32, f32>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher_: Matcher::<f32, f32>::new_Matcher_f32_ref(value_matcher),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IsConstantMatcher_f32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn local_DescribeTo_ostream_ptr_const_fbc9b(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose value (".as_ptr());
        MatcherBase::<f32, f32>::internal_DescribeTo_ostream_ptr_const_8b0ff(
            &raw const (*this).value_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn local_MatchAndExplain_Node_ptr_MatchResultListener_ptr_const_42a08(
        this: *const Self,
        node: *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        rt::temp!(t_1, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_f32(
                OpParameter::<f32, OpEqualTo_f32, OpHash_f32>(Node::op(node)),
                {
                    string::ctor_0(t_1.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).value_matcher_,
                listener,
            )
    }
}

pub static IsConstantMatcher_i32_VTABLE: rt::Const<(rt::VTable<IsConstantMatcher_vtable<i32, Matcher_i32>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: IsConstantMatcher_vtable::<i32, Matcher_i32> { destroy: IsConstantMatcher::<i32, Matcher_i32>::local_dtor_5e8b6, delete: |p0| unsafe {
        IsConstantMatcher::<i32, Matcher_i32>::local_dtor_5e8b6(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: IsConstantMatcher::<i32, Matcher_i32>::local_DescribeTo_ostream_ptr_const_e5ac9, DescribeNegationTo: |p0, p1| unsafe { MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1) }, MatchAndExplain: IsConstantMatcher::<i32, Matcher_i32>::local_MatchAndExplain_Node_ptr_MatchResultListener_ptr_const_82063, _of: std::marker::PhantomData } },
));

impl IsConstantMatcher<i32, Matcher_i32> {
    #[inline]
    pub unsafe fn local_dtor_5e8b6(this: *mut Self) {
        Matcher_i32::dtor(&raw mut (*this).value_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new_Matcher_i32_ref(opcode: IrOpcode_Value, value_matcher: *const Matcher_i32) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher_: Matcher_i32::new(value_matcher),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IsConstantMatcher_i32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn local_DescribeTo_ostream_ptr_const_e5ac9(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose value (".as_ptr());
        MatcherBase::<i32, i32>::internal_DescribeTo_ostream_ptr_const_a6d1b(
            &raw const (*this).value_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn local_MatchAndExplain_Node_ptr_MatchResultListener_ptr_const_82063(
        this: *const Self,
        node: *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        rt::temp!(t_1, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_i32(
                OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node)),
                {
                    string::ctor_0(t_1.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).value_matcher_,
                listener,
            )
    }
}

pub type IsConstantMatcher_isize = IsConstantMatcher<isize, Matcher<isize, isize>>;

pub type IsConstantMatcher_isize_vtable = IsConstantMatcher_vtable<isize, Matcher<isize, isize>>;

pub static IsConstantMatcher_isize_VTABLE: rt::Const<(rt::VTable<IsConstantMatcher_isize_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsConstantMatcher_isize_vtable {
            destroy: IsConstantMatcher_isize::local_dtor_c49a3,
            delete: |p0| unsafe {
                IsConstantMatcher_isize::local_dtor_c49a3(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsConstantMatcher_isize::local_DescribeTo_ostream_ptr_const_c2489,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain:
                IsConstantMatcher_isize::local_MatchAndExplain_Node_ptr_MatchResultListener_ptr_const_381ce,
            _of: std::marker::PhantomData,
        },
    },));

impl IsConstantMatcher_isize {
    #[inline]
    pub unsafe fn local_dtor_c49a3(this: *mut Self) {
        Matcher::<isize, isize>::testing_dtor_bbd55(&raw mut (*this).value_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new_Matcher_isize_ref(opcode: IrOpcode_Value, value_matcher: *const Matcher<isize, isize>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher_: Matcher::<isize, isize>::new_Matcher_isize_ref(value_matcher),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IsConstantMatcher_isize_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn local_DescribeTo_ostream_ptr_const_c2489(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose value (".as_ptr());
        MatcherBase::<isize, isize>::internal_DescribeTo_ostream_ptr_const_90c97(
            &raw const (*this).value_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn local_MatchAndExplain_Node_ptr_MatchResultListener_ptr_const_381ce(
        this: *const Self,
        node: *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        rt::temp!(t_1, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_isize(
                OpParameter::<isize, compiler_OpEqualTo_686cf<isize>, compiler_OpHash_b52b5<isize>>(Node::op(node)),
                {
                    string::ctor_0(t_1.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).value_matcher_,
                listener,
            )
    }
}

pub type IsConstantMatcher_ExternalReference =
    IsConstantMatcher<ExternalReference, Matcher<ExternalReference, ExternalReference>>;

pub type IsConstantMatcher_ExternalReference_vtable =
    IsConstantMatcher_vtable<ExternalReference, Matcher<ExternalReference, ExternalReference>>;

pub static IsConstantMatcher_ExternalReference_VTABLE: rt::Const<(
    rt::VTable<IsConstantMatcher_ExternalReference_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsConstantMatcher_ExternalReference_vtable {
        destroy: IsConstantMatcher_ExternalReference::local_dtor_e0728,
        delete: |p0| unsafe {
            IsConstantMatcher_ExternalReference::local_dtor_e0728(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: IsConstantMatcher_ExternalReference::local_DescribeTo_ostream_ptr_const_88938,
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain:
            IsConstantMatcher_ExternalReference::local_MatchAndExplain_Node_ptr_MatchResultListener_ptr_const_af920,
        _of: std::marker::PhantomData,
    },
},));

impl IsConstantMatcher_ExternalReference {
    #[inline]
    pub unsafe fn local_dtor_e0728(this: *mut Self) {
        Matcher::<ExternalReference, ExternalReference>::testing_dtor_44f87(&raw mut (*this).value_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new_Matcher_ExternalReference_ref(
        opcode: IrOpcode_Value,
        value_matcher: *const Matcher<ExternalReference, ExternalReference>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher_: Matcher::<ExternalReference, ExternalReference>::new_Matcher_ExternalReference_ref(
                value_matcher,
            ),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IsConstantMatcher_ExternalReference_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn local_DescribeTo_ostream_ptr_const_88938(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose value (".as_ptr());
        MatcherBase::<ExternalReference, ExternalReference>::internal_DescribeTo_ostream_ptr_const_66107(
            &raw const (*this).value_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn local_MatchAndExplain_Node_ptr_MatchResultListener_ptr_const_af920(
        this: *const Self,
        node: *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        rt::temp!(t_1, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_ExternalReference(
                OpParameter::<
                    ExternalReference,
                    compiler_OpEqualTo_686cf<ExternalReference>,
                    compiler_OpHash_b52b5<ExternalReference>,
                >(Node::op(node)),
                {
                    string::ctor_0(t_1.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).value_matcher_,
                listener,
            )
    }
}

pub type IsConstantMatcher_Handle_HeapObject = IsConstantMatcher<Handle<HeapObject>, Matcher_Handle_HeapObject>;

pub type IsConstantMatcher_Handle_HeapObject_vtable =
    IsConstantMatcher_vtable<Handle<HeapObject>, Matcher_Handle_HeapObject>;

pub static IsConstantMatcher_Handle_HeapObject_VTABLE: rt::Const<(
    rt::VTable<IsConstantMatcher_Handle_HeapObject_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsConstantMatcher_Handle_HeapObject_vtable {
        destroy: IsConstantMatcher_Handle_HeapObject::local_dtor_6a721,
        delete: |p0| unsafe {
            IsConstantMatcher_Handle_HeapObject::local_dtor_6a721(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: IsConstantMatcher_Handle_HeapObject::local_DescribeTo_ostream_ptr_const_113b4,
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain:
            IsConstantMatcher_Handle_HeapObject::local_MatchAndExplain_Node_ptr_MatchResultListener_ptr_const_0232b,
        _of: std::marker::PhantomData,
    },
},));

impl IsConstantMatcher_Handle_HeapObject {
    #[inline]
    pub unsafe fn local_dtor_6a721(this: *mut Self) {
        Matcher_Handle_HeapObject::testing_dtor_91d19(&raw mut (*this).value_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new_Matcher_Handle_HeapObject_ref(
        opcode: IrOpcode_Value,
        value_matcher: *const Matcher_Handle_HeapObject,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher_: Matcher_Handle_HeapObject::new_Matcher_Handle_HeapObject_ref(value_matcher),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IsConstantMatcher_Handle_HeapObject_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn local_DescribeTo_ostream_ptr_const_113b4(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose value (".as_ptr());
        MatcherBase_Handle_HeapObject::internal_DescribeTo_ostream_ptr_const_145cd(
            &raw const (*this).value_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn local_MatchAndExplain_Node_ptr_MatchResultListener_ptr_const_0232b(
        this: *const Self,
        node: *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        rt::temp!(t_1, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_Handle_HeapObject(
                OpParameter::<
                    Handle<HeapObject>,
                    compiler_OpEqualTo_47585<Handle<HeapObject>>,
                    compiler_OpHash_e91c9<Handle<HeapObject>>,
                >(Node::op(node)),
                {
                    string::ctor_0(t_1.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).value_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsFloat64ConstantMatcher {
    pub base: TestNodeMatcher,
    pub value_matcher_: Matcher<f64, f64>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsFloat64ConstantMatcher_vtable {
    pub destroy: unsafe fn(*mut IsFloat64ConstantMatcher),
    pub delete: unsafe fn(*mut IsFloat64ConstantMatcher),
    pub DescribeTo: unsafe fn(*const IsFloat64ConstantMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsFloat64ConstantMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsFloat64ConstantMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsFloat64ConstantMatcher_VTABLE: rt::Const<(rt::VTable<IsFloat64ConstantMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsFloat64ConstantMatcher_vtable {
            destroy: IsFloat64ConstantMatcher::dtor,
            delete: |p0| unsafe {
                IsFloat64ConstantMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsFloat64ConstantMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsFloat64ConstantMatcher::MatchAndExplain,
        },
    },));

impl IsFloat64ConstantMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<f64, f64>::testing_dtor_bd852(&raw mut (*this).value_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcode_Value, value_matcher: *const Matcher<f64, f64>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher_: Matcher::<f64, f64>::testing_new_Matcher_f64_ref_5f21a(value_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IsFloat64ConstantMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose value (".as_ptr());
        MatcherBase::<f64, f64>::internal_DescribeTo_ostream_ptr_const_e98bfb8c1ac2199f(
            &raw const (*this).value_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_f64(
                &Float64::get_scalar(OpParameter::<
                    Float64,
                    compiler_OpEqualTo_686cf<Float64>,
                    compiler_OpHash_b52b5<Float64>,
                >(Node::op(node))),
                {
                    string::ctor_0(t_1.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).value_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsSelectMatcher {
    pub base: TestNodeMatcher,
    pub type_matcher_: Matcher<MachineRepresentation, MachineRepresentation>,
    pub value0_matcher_: Matcher<*mut Node, *mut Node>,
    pub value1_matcher_: Matcher<*mut Node, *mut Node>,
    pub value2_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsSelectMatcher_vtable {
    pub destroy: unsafe fn(*mut IsSelectMatcher),
    pub delete: unsafe fn(*mut IsSelectMatcher),
    pub DescribeTo: unsafe fn(*const IsSelectMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsSelectMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsSelectMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsSelectMatcher_VTABLE: rt::Const<(rt::VTable<IsSelectMatcher_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsSelectMatcher_vtable {
        destroy: IsSelectMatcher::dtor,
        delete: |p0| unsafe {
            IsSelectMatcher::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: IsSelectMatcher::DescribeTo,
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: IsSelectMatcher::MatchAndExplain,
    },
},));

impl IsSelectMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).value2_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).value1_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).value0_matcher_);
        Matcher::<MachineRepresentation, MachineRepresentation>::testing_dtor_f0842(&raw mut (*this).type_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        type_matcher: *const Matcher<MachineRepresentation, MachineRepresentation>,
        value0_matcher: *const Matcher<*mut Node, *mut Node>,
        value1_matcher: *const Matcher<*mut Node, *mut Node>,
        value2_matcher: *const Matcher<*mut Node, *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcode::kSelect),
            type_matcher_:
                Matcher::<MachineRepresentation, MachineRepresentation>::new_Matcher_MachineRepresentation_ref(
                    type_matcher,
                ),
            value0_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(value0_matcher),
            value1_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(value1_matcher),
            value2_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(value2_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IsSelectMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose representation (".as_ptr());
        MatcherBase::<u8, u8>::internal_DescribeTo_ostream_ptr_const_08f95(&raw const (*this).type_matcher_.base, os);
        op_shl_char_traits_i8_i8_ptr(os, c"), value0 (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).value0_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), value1 (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).value1_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and value2 (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).value2_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_MachineRepresentation(
                &(*SelectParametersOf(Node::op(node))).representation(),
                {
                    string::ctor_0(t_1.p(), c"representation".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).type_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 0),
                {
                    string::ctor_0(t_2.p(), c"value0".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).value0_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 1),
                {
                    string::ctor_0(t_3.p(), c"value1".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).value1_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 2),
                {
                    string::ctor_0(t_4.p(), c"value2".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).value2_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsPhiMatcher {
    pub base: TestNodeMatcher,
    pub type_matcher_: Matcher<MachineRepresentation, MachineRepresentation>,
    pub value0_matcher_: Matcher<*mut Node, *mut Node>,
    pub value1_matcher_: Matcher<*mut Node, *mut Node>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsPhiMatcher_vtable {
    pub destroy: unsafe fn(*mut IsPhiMatcher),
    pub delete: unsafe fn(*mut IsPhiMatcher),
    pub DescribeTo: unsafe fn(*const IsPhiMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsPhiMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsPhiMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsPhiMatcher_VTABLE: rt::Const<(rt::VTable<IsPhiMatcher_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsPhiMatcher_vtable {
        destroy: IsPhiMatcher::dtor,
        delete: |p0| unsafe {
            IsPhiMatcher::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: IsPhiMatcher::DescribeTo,
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: IsPhiMatcher::MatchAndExplain,
    },
},));

impl IsPhiMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).value1_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).value0_matcher_);
        Matcher::<MachineRepresentation, MachineRepresentation>::testing_dtor_f0842(&raw mut (*this).type_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        type_matcher: *const Matcher<MachineRepresentation, MachineRepresentation>,
        value0_matcher: *const Matcher<*mut Node, *mut Node>,
        value1_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcode::kPhi),
            type_matcher_:
                Matcher::<MachineRepresentation, MachineRepresentation>::new_Matcher_MachineRepresentation_ref(
                    type_matcher,
                ),
            value0_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(value0_matcher),
            value1_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(value1_matcher),
            control_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IsPhiMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose representation (".as_ptr());
        MatcherBase::<u8, u8>::internal_DescribeTo_ostream_ptr_const_08f95(&raw const (*this).type_matcher_.base, os);
        op_shl_char_traits_i8_i8_ptr(os, c"), value0 (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).value0_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), value1 (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).value1_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_MachineRepresentation(
                &PhiRepresentationOf(Node::op(node)),
                {
                    string::ctor_0(t_1.p(), c"representation".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).type_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 0),
                {
                    string::ctor_0(t_2.p(), c"value0".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).value0_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 1),
                {
                    string::ctor_0(t_3.p(), c"value1".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).value1_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetControlInput(node, 0),
                {
                    string::ctor_0(t_4.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).control_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsPhi2Matcher {
    pub base: TestNodeMatcher,
    pub type_matcher_: Matcher<MachineRepresentation, MachineRepresentation>,
    pub value0_matcher_: Matcher<*mut Node, *mut Node>,
    pub value1_matcher_: Matcher<*mut Node, *mut Node>,
    pub value2_matcher_: Matcher<*mut Node, *mut Node>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsPhi2Matcher_vtable {
    pub destroy: unsafe fn(*mut IsPhi2Matcher),
    pub delete: unsafe fn(*mut IsPhi2Matcher),
    pub DescribeTo: unsafe fn(*const IsPhi2Matcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsPhi2Matcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsPhi2Matcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsPhi2Matcher_VTABLE: rt::Const<(rt::VTable<IsPhi2Matcher_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsPhi2Matcher_vtable {
        destroy: IsPhi2Matcher::dtor,
        delete: |p0| unsafe {
            IsPhi2Matcher::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: IsPhi2Matcher::DescribeTo,
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: IsPhi2Matcher::MatchAndExplain,
    },
},));

impl IsPhi2Matcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).value2_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).value1_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).value0_matcher_);
        Matcher::<MachineRepresentation, MachineRepresentation>::testing_dtor_f0842(&raw mut (*this).type_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        type_matcher: *const Matcher<MachineRepresentation, MachineRepresentation>,
        value0_matcher: *const Matcher<*mut Node, *mut Node>,
        value1_matcher: *const Matcher<*mut Node, *mut Node>,
        value2_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcode::kPhi);
        *(this as *mut *const rt::Table) = &raw const IsPhi2Matcher_VTABLE.0.0.slots as *const rt::Table;
        (*this).type_matcher_ =
            Matcher::<MachineRepresentation, MachineRepresentation>::new_Matcher_MachineRepresentation_ref(
                type_matcher,
            );
        (*this).value0_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(value0_matcher);
        (*this).value1_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(value1_matcher);
        (*this).value2_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(value2_matcher);
        (*this).control_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher);
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose representation (".as_ptr());
        MatcherBase::<u8, u8>::internal_DescribeTo_ostream_ptr_const_08f95(&raw const (*this).type_matcher_.base, os);
        op_shl_char_traits_i8_i8_ptr(os, c"), value0 (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).value0_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), value1 (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).value1_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), value2 (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).value2_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_MachineRepresentation(
                &PhiRepresentationOf(Node::op(node)),
                {
                    string::ctor_0(t_1.p(), c"representation".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).type_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 0),
                {
                    string::ctor_0(t_2.p(), c"value0".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).value0_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 1),
                {
                    string::ctor_0(t_3.p(), c"value1".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).value1_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 2),
                {
                    string::ctor_0(t_4.p(), c"value2".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).value2_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetControlInput(node, 0),
                {
                    string::ctor_0(t_5.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
                &raw const (*this).control_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsEffectPhiMatcher {
    pub base: TestNodeMatcher,
    pub effect0_matcher_: Matcher<*mut Node, *mut Node>,
    pub effect1_matcher_: Matcher<*mut Node, *mut Node>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsEffectPhiMatcher_vtable {
    pub destroy: unsafe fn(*mut IsEffectPhiMatcher),
    pub delete: unsafe fn(*mut IsEffectPhiMatcher),
    pub DescribeTo: unsafe fn(*const IsEffectPhiMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsEffectPhiMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsEffectPhiMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsEffectPhiMatcher_VTABLE: rt::Const<(rt::VTable<IsEffectPhiMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsEffectPhiMatcher_vtable {
            destroy: IsEffectPhiMatcher::dtor,
            delete: |p0| unsafe {
                IsEffectPhiMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsEffectPhiMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsEffectPhiMatcher::MatchAndExplain,
        },
    },));

impl IsEffectPhiMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).effect1_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).effect0_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        effect0_matcher: *const Matcher<*mut Node, *mut Node>,
        effect1_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcode::kEffectPhi),
            effect0_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(effect0_matcher),
            effect1_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(effect1_matcher),
            control_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IsEffectPhiMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c"), effect0 (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).effect0_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), effect1 (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).effect1_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetEffectInput(node, 0),
                {
                    string::ctor_0(t_1.p(), c"effect0".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).effect0_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetEffectInput(node, 1),
                {
                    string::ctor_0(t_2.p(), c"effect1".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).effect1_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetControlInput(node, 0),
                {
                    string::ctor_0(t_3.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).control_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsProjectionMatcher {
    pub base: TestNodeMatcher,
    pub index_matcher_: Matcher<usize, usize>,
    pub base_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsProjectionMatcher_vtable {
    pub destroy: unsafe fn(*mut IsProjectionMatcher),
    pub delete: unsafe fn(*mut IsProjectionMatcher),
    pub DescribeTo: unsafe fn(*const IsProjectionMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsProjectionMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsProjectionMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsProjectionMatcher_VTABLE: rt::Const<(rt::VTable<IsProjectionMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsProjectionMatcher_vtable {
            destroy: IsProjectionMatcher::dtor,
            delete: |p0| unsafe {
                IsProjectionMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsProjectionMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsProjectionMatcher::MatchAndExplain,
        },
    },));

impl IsProjectionMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).base_matcher_);
        Matcher::<usize, usize>::testing_dtor_aa797(&raw mut (*this).index_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        index_matcher: *const Matcher<usize, usize>,
        base_matcher: *const Matcher<*mut Node, *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcode::kProjection),
            index_matcher_: Matcher::<usize, usize>::testing_new_Matcher_usize_ref_a379f(index_matcher),
            base_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(base_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IsProjectionMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose index (".as_ptr());
        MatcherBase::<usize, usize>::internal_DescribeTo_ostream_ptr_const_74edb(
            &raw const (*this).index_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and base (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).base_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_usize(
                OpParameter::<usize, compiler_OpEqualTo_686cf<usize>, compiler_OpHash_b52b5<usize>>(Node::op(node)),
                {
                    string::ctor_0(t_1.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).index_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 0),
                {
                    string::ctor_0(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).base_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsCallMatcher {
    pub base: TestNodeMatcher,
    pub descriptor_matcher_: Matcher<*const CallDescriptor, *const CallDescriptor>,
    pub value_matchers_: vector_Matcher_Node_ptr,
    pub effect_matcher_: Matcher<*mut Node, *mut Node>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsCallMatcher_vtable {
    pub destroy: unsafe fn(*mut IsCallMatcher),
    pub delete: unsafe fn(*mut IsCallMatcher),
    pub DescribeTo: unsafe fn(*const IsCallMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsCallMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsCallMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsCallMatcher_VTABLE: rt::Const<(rt::VTable<IsCallMatcher_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsCallMatcher_vtable {
        destroy: IsCallMatcher::dtor,
        delete: |p0| unsafe {
            IsCallMatcher::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: IsCallMatcher::DescribeTo,
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: IsCallMatcher::MatchAndExplain,
    },
},));

impl IsCallMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).effect_matcher_);
        vector_Matcher_Node_ptr::__Cr_dtor_d7bd3::<*mut Node>(&raw mut (*this).value_matchers_);
        Matcher::<*const CallDescriptor, *const CallDescriptor>::testing_dtor_88c4d(
            &raw mut (*this).descriptor_matcher_,
        );
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        descriptor_matcher: *const Matcher<*const CallDescriptor, *const CallDescriptor>,
        value_matchers: *const vector_Matcher_Node_ptr,
        effect_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcode::kCall);
        *(this as *mut *const rt::Table) = &raw const IsCallMatcher_VTABLE.0.0.slots as *const rt::Table;
        (*this).descriptor_matcher_ =
            Matcher::<*const CallDescriptor, *const CallDescriptor>::new_Matcher_const_CallDescriptor_ptr_ref(
                descriptor_matcher,
            );
        vector_Matcher_Node_ptr::ctor_vector_Matcher_Node_ptr_ref(&raw mut (*this).value_matchers_, value_matchers);
        (*this).effect_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(effect_matcher);
        (*this).control_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher);
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        for i in 0..vector_Matcher_Node_ptr::size(&raw const (*this).value_matchers_) {
            if i == 0 {
                op_shl_char_traits_i8_i8_ptr(os, c" whose value0 (".as_ptr());
            } else {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c"), value".as_ptr()), i),
                    c" (".as_ptr(),
                );
            }
            MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
                vector_Matcher_Node_ptr::op_index_const(&raw const (*this).value_matchers_, i)
                    as *const MatcherBase<*mut Node, *mut Node>,
                os,
            );
        }
        op_shl_char_traits_i8_i8_ptr(os, c"), effect (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).effect_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        if {
            rt::temp!(t_1, string);
            !TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
                || !PrintMatchAndExplain_const_CallDescriptor_ptr(
                    &CallDescriptorOf(Node::op(node)),
                    {
                        string::ctor_0(t_1.p(), c"descriptor".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_1.live()
                    },
                    &raw const (*this).descriptor_matcher_,
                    listener,
                )
        } {
            return false;
        }
        for i in 0..vector_Matcher_Node_ptr::size(&raw const (*this).value_matchers_) {
            rt::local!(ost, ostringstream);
            ostringstream::ctor(ost);
            let _ost = rt::guard(ost);
            ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(ost as *mut ostream, c"value".as_ptr()), i);
            if {
                rt::temp!(t_2, string);
                !PrintMatchAndExplain_Node_ptr(
                    &NodeProperties::GetValueInput(node, i as i32),
                    {
                        ostringstream::str__const(t_2.p(), ost);
                        t_2.live()
                    },
                    vector_Matcher_Node_ptr::op_index_const(&raw const (*this).value_matchers_, i),
                    listener,
                )
            } {
                return false;
            }
        }
        let mut effect_node: *mut Node = std::ptr::null_mut::<Node>();
        let mut control_node: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::FirstEffectIndex(node) < Node::InputCount(node) {
            effect_node = NodeProperties::GetEffectInput(node, 0);
        }
        if NodeProperties::FirstControlIndex(node) < Node::InputCount(node) {
            control_node = NodeProperties::GetControlInput(node, 0);
        }
        {
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            string::ctor_0(t_3.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
            PrintMatchAndExplain_Node_ptr(
                &raw const effect_node,
                t_3.live(),
                &raw const (*this).effect_matcher_,
                listener,
            ) && PrintMatchAndExplain_Node_ptr(
                &raw const control_node,
                {
                    string::ctor_0(t_4.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).control_matcher_,
                listener,
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTailCallMatcher {
    pub base: TestNodeMatcher,
    pub descriptor_matcher_: Matcher<*const CallDescriptor, *const CallDescriptor>,
    pub value_matchers_: vector_Matcher_Node_ptr,
    pub effect_matcher_: Matcher<*mut Node, *mut Node>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTailCallMatcher_vtable {
    pub destroy: unsafe fn(*mut IsTailCallMatcher),
    pub delete: unsafe fn(*mut IsTailCallMatcher),
    pub DescribeTo: unsafe fn(*const IsTailCallMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsTailCallMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsTailCallMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsTailCallMatcher_VTABLE: rt::Const<(rt::VTable<IsTailCallMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsTailCallMatcher_vtable {
            destroy: IsTailCallMatcher::dtor,
            delete: |p0| unsafe {
                IsTailCallMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsTailCallMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsTailCallMatcher::MatchAndExplain,
        },
    },));

impl IsTailCallMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).effect_matcher_);
        vector_Matcher_Node_ptr::__Cr_dtor_d7bd3::<*mut Node>(&raw mut (*this).value_matchers_);
        Matcher::<*const CallDescriptor, *const CallDescriptor>::testing_dtor_88c4d(
            &raw mut (*this).descriptor_matcher_,
        );
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        descriptor_matcher: *const Matcher<*const CallDescriptor, *const CallDescriptor>,
        value_matchers: *const vector_Matcher_Node_ptr,
        effect_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcode::kTailCall);
        *(this as *mut *const rt::Table) = &raw const IsTailCallMatcher_VTABLE.0.0.slots as *const rt::Table;
        (*this).descriptor_matcher_ =
            Matcher::<*const CallDescriptor, *const CallDescriptor>::new_Matcher_const_CallDescriptor_ptr_ref(
                descriptor_matcher,
            );
        vector_Matcher_Node_ptr::ctor_vector_Matcher_Node_ptr_ref(&raw mut (*this).value_matchers_, value_matchers);
        (*this).effect_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(effect_matcher);
        (*this).control_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher);
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        for i in 0..vector_Matcher_Node_ptr::size(&raw const (*this).value_matchers_) {
            if i == 0 {
                op_shl_char_traits_i8_i8_ptr(os, c" whose value0 (".as_ptr());
            } else {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c"), value".as_ptr()), i),
                    c" (".as_ptr(),
                );
            }
            MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
                vector_Matcher_Node_ptr::op_index_const(&raw const (*this).value_matchers_, i)
                    as *const MatcherBase<*mut Node, *mut Node>,
                os,
            );
        }
        op_shl_char_traits_i8_i8_ptr(os, c"), effect (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).effect_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        if {
            rt::temp!(t_1, string);
            !TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
                || !PrintMatchAndExplain_const_CallDescriptor_ptr(
                    &CallDescriptorOf(Node::op(node)),
                    {
                        string::ctor_0(t_1.p(), c"descriptor".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_1.live()
                    },
                    &raw const (*this).descriptor_matcher_,
                    listener,
                )
        } {
            return false;
        }
        for i in 0..vector_Matcher_Node_ptr::size(&raw const (*this).value_matchers_) {
            rt::local!(ost, ostringstream);
            ostringstream::ctor(ost);
            let _ost = rt::guard(ost);
            ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(ost as *mut ostream, c"value".as_ptr()), i);
            if {
                rt::temp!(t_2, string);
                !PrintMatchAndExplain_Node_ptr(
                    &NodeProperties::GetValueInput(node, i as i32),
                    {
                        ostringstream::str__const(t_2.p(), ost);
                        t_2.live()
                    },
                    vector_Matcher_Node_ptr::op_index_const(&raw const (*this).value_matchers_, i),
                    listener,
                )
            } {
                return false;
            }
        }
        let mut effect_node: *mut Node = std::ptr::null_mut::<Node>();
        let mut control_node: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::FirstEffectIndex(node) < Node::InputCount(node) {
            effect_node = NodeProperties::GetEffectInput(node, 0);
        }
        if NodeProperties::FirstControlIndex(node) < Node::InputCount(node) {
            control_node = NodeProperties::GetControlInput(node, 0);
        }
        {
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            string::ctor_0(t_3.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
            PrintMatchAndExplain_Node_ptr(
                &raw const effect_node,
                t_3.live(),
                &raw const (*this).effect_matcher_,
                listener,
            ) && PrintMatchAndExplain_Node_ptr(
                &raw const control_node,
                {
                    string::ctor_0(t_4.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).control_matcher_,
                listener,
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsSpeculativeBinopMatcher {
    pub base: TestNodeMatcher,
    pub hint_matcher_: Matcher_NumberOperationHint,
    pub lhs_matcher_: Matcher<*mut Node, *mut Node>,
    pub rhs_matcher_: Matcher<*mut Node, *mut Node>,
    pub effect_matcher_: Matcher<*mut Node, *mut Node>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsSpeculativeBinopMatcher_vtable {
    pub destroy: unsafe fn(*mut IsSpeculativeBinopMatcher),
    pub delete: unsafe fn(*mut IsSpeculativeBinopMatcher),
    pub DescribeTo: unsafe fn(*const IsSpeculativeBinopMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsSpeculativeBinopMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsSpeculativeBinopMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsSpeculativeBinopMatcher_VTABLE: rt::Const<(rt::VTable<IsSpeculativeBinopMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsSpeculativeBinopMatcher_vtable {
            destroy: IsSpeculativeBinopMatcher::dtor,
            delete: |p0| unsafe {
                IsSpeculativeBinopMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe { TestNodeMatcher::DescribeTo(p0 as *const TestNodeMatcher, p1) },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsSpeculativeBinopMatcher::MatchAndExplain,
        },
    },));

impl IsSpeculativeBinopMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).effect_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).rhs_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).lhs_matcher_);
        Matcher_NumberOperationHint::dtor(&raw mut (*this).hint_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: IrOpcode_Value,
        hint_matcher: *const Matcher_NumberOperationHint,
        lhs_matcher: *const Matcher<*mut Node, *mut Node>,
        rhs_matcher: *const Matcher<*mut Node, *mut Node>,
        effect_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(opcode);
        *(this as *mut *const rt::Table) = &raw const IsSpeculativeBinopMatcher_VTABLE.0.0.slots as *const rt::Table;
        (*this).hint_matcher_ = Matcher_NumberOperationHint::new(hint_matcher);
        (*this).lhs_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(lhs_matcher);
        (*this).rhs_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(rhs_matcher);
        (*this).effect_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(effect_matcher);
        (*this).control_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher);
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_NumberOperationHint(
                &NumberOperationHintOf(Node::op(node)),
                {
                    string::ctor_0(t_1.p(), c"hints".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).hint_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 0),
                {
                    string::ctor_0(t_2.p(), c"lhs".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).lhs_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 1),
                {
                    string::ctor_0(t_3.p(), c"rhs".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).rhs_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetEffectInput(node, 0),
                {
                    string::ctor_0(t_4.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).effect_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetControlInput(node, 0),
                {
                    string::ctor_0(t_5.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
                &raw const (*this).control_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsAllocateMatcher {
    pub base: TestNodeMatcher,
    pub size_matcher_: Matcher<*mut Node, *mut Node>,
    pub effect_matcher_: Matcher<*mut Node, *mut Node>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsAllocateMatcher_vtable {
    pub destroy: unsafe fn(*mut IsAllocateMatcher),
    pub delete: unsafe fn(*mut IsAllocateMatcher),
    pub DescribeTo: unsafe fn(*const IsAllocateMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsAllocateMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsAllocateMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsAllocateMatcher_VTABLE: rt::Const<(rt::VTable<IsAllocateMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsAllocateMatcher_vtable {
            destroy: IsAllocateMatcher::dtor,
            delete: |p0| unsafe {
                IsAllocateMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe { TestNodeMatcher::DescribeTo(p0 as *const TestNodeMatcher, p1) },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsAllocateMatcher::MatchAndExplain,
        },
    },));

impl IsAllocateMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).effect_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).size_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        size_matcher: *const Matcher<*mut Node, *mut Node>,
        effect_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcode::kAllocate),
            size_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(size_matcher),
            effect_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(effect_matcher),
            control_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IsAllocateMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 0),
                {
                    string::ctor_0(t_1.p(), c"size".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).size_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetEffectInput(node, 0),
                {
                    string::ctor_0(t_2.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).effect_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetControlInput(node, 0),
                {
                    string::ctor_0(t_3.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).control_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadFieldMatcher {
    pub base: TestNodeMatcher,
    pub access_matcher_: Matcher<FieldAccess, FieldAccess>,
    pub base_matcher_: Matcher<*mut Node, *mut Node>,
    pub effect_matcher_: Matcher<*mut Node, *mut Node>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadFieldMatcher_vtable {
    pub destroy: unsafe fn(*mut IsLoadFieldMatcher),
    pub delete: unsafe fn(*mut IsLoadFieldMatcher),
    pub DescribeTo: unsafe fn(*const IsLoadFieldMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsLoadFieldMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsLoadFieldMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsLoadFieldMatcher_VTABLE: rt::Const<(rt::VTable<IsLoadFieldMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsLoadFieldMatcher_vtable {
            destroy: IsLoadFieldMatcher::dtor,
            delete: |p0| unsafe {
                IsLoadFieldMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsLoadFieldMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsLoadFieldMatcher::MatchAndExplain,
        },
    },));

impl IsLoadFieldMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).effect_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).base_matcher_);
        Matcher::<FieldAccess, FieldAccess>::testing_dtor_5acd9(&raw mut (*this).access_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        access_matcher: *const Matcher<FieldAccess, FieldAccess>,
        base_matcher: *const Matcher<*mut Node, *mut Node>,
        effect_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcode::kLoadField),
            access_matcher_: Matcher::<FieldAccess, FieldAccess>::new_Matcher_FieldAccess_ref(access_matcher),
            base_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(base_matcher),
            effect_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(effect_matcher),
            control_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IsLoadFieldMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose access (".as_ptr());
        MatcherBase::<FieldAccess, FieldAccess>::internal_DescribeTo_ostream_ptr_const_50a98(
            &raw const (*this).access_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), base (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).base_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), effect (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).effect_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_FieldAccess(
                FieldAccessOf(Node::op(node)),
                {
                    string::ctor_0(t_1.p(), c"access".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).access_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 0),
                {
                    string::ctor_0(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).base_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetEffectInput(node, 0),
                {
                    string::ctor_0(t_3.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).effect_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetControlInput(node, 0),
                {
                    string::ctor_0(t_4.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).control_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreFieldMatcher {
    pub base: TestNodeMatcher,
    pub access_matcher_: Matcher<FieldAccess, FieldAccess>,
    pub base_matcher_: Matcher<*mut Node, *mut Node>,
    pub value_matcher_: Matcher<*mut Node, *mut Node>,
    pub effect_matcher_: Matcher<*mut Node, *mut Node>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreFieldMatcher_vtable {
    pub destroy: unsafe fn(*mut IsStoreFieldMatcher),
    pub delete: unsafe fn(*mut IsStoreFieldMatcher),
    pub DescribeTo: unsafe fn(*const IsStoreFieldMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsStoreFieldMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsStoreFieldMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsStoreFieldMatcher_VTABLE: rt::Const<(rt::VTable<IsStoreFieldMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsStoreFieldMatcher_vtable {
            destroy: IsStoreFieldMatcher::dtor,
            delete: |p0| unsafe {
                IsStoreFieldMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsStoreFieldMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsStoreFieldMatcher::MatchAndExplain,
        },
    },));

impl IsStoreFieldMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).effect_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).value_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).base_matcher_);
        Matcher::<FieldAccess, FieldAccess>::testing_dtor_5acd9(&raw mut (*this).access_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        access_matcher: *const Matcher<FieldAccess, FieldAccess>,
        base_matcher: *const Matcher<*mut Node, *mut Node>,
        value_matcher: *const Matcher<*mut Node, *mut Node>,
        effect_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcode::kStoreField);
        *(this as *mut *const rt::Table) = &raw const IsStoreFieldMatcher_VTABLE.0.0.slots as *const rt::Table;
        (*this).access_matcher_ = Matcher::<FieldAccess, FieldAccess>::new_Matcher_FieldAccess_ref(access_matcher);
        (*this).base_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(base_matcher);
        (*this).value_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(value_matcher);
        (*this).effect_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(effect_matcher);
        (*this).control_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher);
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose access (".as_ptr());
        MatcherBase::<FieldAccess, FieldAccess>::internal_DescribeTo_ostream_ptr_const_50a98(
            &raw const (*this).access_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), base (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).base_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), value (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).value_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), effect (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).effect_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_FieldAccess(
                FieldAccessOf(Node::op(node)),
                {
                    string::ctor_0(t_1.p(), c"access".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).access_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 0),
                {
                    string::ctor_0(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).base_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 1),
                {
                    string::ctor_0(t_3.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).value_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetEffectInput(node, 0),
                {
                    string::ctor_0(t_4.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).effect_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetControlInput(node, 0),
                {
                    string::ctor_0(t_5.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
                &raw const (*this).control_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadElementMatcher {
    pub base: TestNodeMatcher,
    pub access_matcher_: Matcher<ElementAccess, ElementAccess>,
    pub base_matcher_: Matcher<*mut Node, *mut Node>,
    pub index_matcher_: Matcher<*mut Node, *mut Node>,
    pub effect_matcher_: Matcher<*mut Node, *mut Node>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadElementMatcher_vtable {
    pub destroy: unsafe fn(*mut IsLoadElementMatcher),
    pub delete: unsafe fn(*mut IsLoadElementMatcher),
    pub DescribeTo: unsafe fn(*const IsLoadElementMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsLoadElementMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsLoadElementMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsLoadElementMatcher_VTABLE: rt::Const<(rt::VTable<IsLoadElementMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsLoadElementMatcher_vtable {
            destroy: IsLoadElementMatcher::dtor,
            delete: |p0| unsafe {
                IsLoadElementMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsLoadElementMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsLoadElementMatcher::MatchAndExplain,
        },
    },));

impl IsLoadElementMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).effect_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).index_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).base_matcher_);
        Matcher::<ElementAccess, ElementAccess>::testing_dtor_0c022(&raw mut (*this).access_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        access_matcher: *const Matcher<ElementAccess, ElementAccess>,
        base_matcher: *const Matcher<*mut Node, *mut Node>,
        index_matcher: *const Matcher<*mut Node, *mut Node>,
        effect_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcode::kLoadElement);
        *(this as *mut *const rt::Table) = &raw const IsLoadElementMatcher_VTABLE.0.0.slots as *const rt::Table;
        (*this).access_matcher_ =
            Matcher::<ElementAccess, ElementAccess>::new_Matcher_ElementAccess_ref(access_matcher);
        (*this).base_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(base_matcher);
        (*this).index_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(index_matcher);
        (*this).effect_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(effect_matcher);
        (*this).control_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher);
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose access (".as_ptr());
        MatcherBase::<ElementAccess, ElementAccess>::internal_DescribeTo_ostream_ptr_const_3a6d5(
            &raw const (*this).access_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), base (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).base_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), index (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).index_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), effect (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).effect_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_ElementAccess(
                ElementAccessOf(Node::op(node)),
                {
                    string::ctor_0(t_1.p(), c"access".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).access_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 0),
                {
                    string::ctor_0(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).base_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 1),
                {
                    string::ctor_0(t_3.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).index_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetEffectInput(node, 0),
                {
                    string::ctor_0(t_4.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).effect_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetControlInput(node, 0),
                {
                    string::ctor_0(t_5.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
                &raw const (*this).control_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreElementMatcher {
    pub base: TestNodeMatcher,
    pub access_matcher_: Matcher<ElementAccess, ElementAccess>,
    pub base_matcher_: Matcher<*mut Node, *mut Node>,
    pub index_matcher_: Matcher<*mut Node, *mut Node>,
    pub value_matcher_: Matcher<*mut Node, *mut Node>,
    pub effect_matcher_: Matcher<*mut Node, *mut Node>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreElementMatcher_vtable {
    pub destroy: unsafe fn(*mut IsStoreElementMatcher),
    pub delete: unsafe fn(*mut IsStoreElementMatcher),
    pub DescribeTo: unsafe fn(*const IsStoreElementMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsStoreElementMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsStoreElementMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsStoreElementMatcher_VTABLE: rt::Const<(rt::VTable<IsStoreElementMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsStoreElementMatcher_vtable {
            destroy: IsStoreElementMatcher::dtor,
            delete: |p0| unsafe {
                IsStoreElementMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsStoreElementMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsStoreElementMatcher::MatchAndExplain,
        },
    },));

impl IsStoreElementMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).effect_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).value_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).index_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).base_matcher_);
        Matcher::<ElementAccess, ElementAccess>::testing_dtor_0c022(&raw mut (*this).access_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        access_matcher: *const Matcher<ElementAccess, ElementAccess>,
        base_matcher: *const Matcher<*mut Node, *mut Node>,
        index_matcher: *const Matcher<*mut Node, *mut Node>,
        value_matcher: *const Matcher<*mut Node, *mut Node>,
        effect_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcode::kStoreElement);
        *(this as *mut *const rt::Table) = &raw const IsStoreElementMatcher_VTABLE.0.0.slots as *const rt::Table;
        (*this).access_matcher_ =
            Matcher::<ElementAccess, ElementAccess>::new_Matcher_ElementAccess_ref(access_matcher);
        (*this).base_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(base_matcher);
        (*this).index_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(index_matcher);
        (*this).value_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(value_matcher);
        (*this).effect_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(effect_matcher);
        (*this).control_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher);
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose access (".as_ptr());
        MatcherBase::<ElementAccess, ElementAccess>::internal_DescribeTo_ostream_ptr_const_3a6d5(
            &raw const (*this).access_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), base (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).base_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), index (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).index_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), value (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).value_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), effect (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).effect_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        rt::temp!(t_6, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_ElementAccess(
                ElementAccessOf(Node::op(node)),
                {
                    string::ctor_0(t_1.p(), c"access".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).access_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 0),
                {
                    string::ctor_0(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).base_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 1),
                {
                    string::ctor_0(t_3.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).index_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 2),
                {
                    string::ctor_0(t_4.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).value_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetEffectInput(node, 0),
                {
                    string::ctor_0(t_5.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
                &raw const (*this).effect_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetControlInput(node, 0),
                {
                    string::ctor_0(t_6.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                },
                &raw const (*this).control_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher_: Matcher<MachineType, MachineType>,
    pub base_matcher_: Matcher<*mut Node, *mut Node>,
    pub index_matcher_: Matcher<*mut Node, *mut Node>,
    pub effect_matcher_: Matcher<*mut Node, *mut Node>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadMatcher_vtable {
    pub destroy: unsafe fn(*mut IsLoadMatcher),
    pub delete: unsafe fn(*mut IsLoadMatcher),
    pub DescribeTo: unsafe fn(*const IsLoadMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsLoadMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsLoadMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsLoadMatcher_VTABLE: rt::Const<(rt::VTable<IsLoadMatcher_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsLoadMatcher_vtable {
        destroy: IsLoadMatcher::dtor,
        delete: |p0| unsafe {
            IsLoadMatcher::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: IsLoadMatcher::DescribeTo,
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: IsLoadMatcher::MatchAndExplain,
    },
},));

impl IsLoadMatcher {
    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose rep (".as_ptr());
        MatcherBase::<MachineType, MachineType>::internal_DescribeTo_ostream_ptr_const_87c54(
            &raw const (*this).rep_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), base (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).base_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), index (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).index_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), effect (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).effect_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        rep_matcher: *const Matcher<MachineType, MachineType>,
        base_matcher: *const Matcher<*mut Node, *mut Node>,
        index_matcher: *const Matcher<*mut Node, *mut Node>,
        effect_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcode::kLoad);
        *(this as *mut *const rt::Table) = &raw const IsLoadMatcher_VTABLE.0.0.slots as *const rt::Table;
        (*this).rep_matcher_ = Matcher::<MachineType, MachineType>::new_Matcher_MachineType_ref(rep_matcher);
        (*this).base_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(base_matcher);
        (*this).index_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(index_matcher);
        (*this).effect_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(effect_matcher);
        (*this).control_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher);
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        let mut effect_node: *mut Node = std::ptr::null_mut::<Node>();
        let mut control_node: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::FirstEffectIndex(node) < Node::InputCount(node) {
            effect_node = NodeProperties::GetEffectInput(node, 0);
        }
        if NodeProperties::FirstControlIndex(node) < Node::InputCount(node) {
            control_node = NodeProperties::GetControlInput(node, 0);
        }
        let rep: MachineType = if IrOpcode::kLoadFromObject == Node::opcode(node) {
            (*ObjectAccessOf(Node::op(node))).machine_type
        } else {
            LoadRepresentationOf(Node::op(node))
        };
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
                && PrintMatchAndExplain_MachineType(
                    &raw const rep,
                    {
                        string::ctor_0(t_1.p(), c"rep".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_1.live()
                    },
                    &raw const (*this).rep_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &NodeProperties::GetValueInput(node, 0),
                    {
                        string::ctor_0(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    &raw const (*this).base_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &NodeProperties::GetValueInput(node, 1),
                    {
                        string::ctor_0(t_3.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    &raw const (*this).index_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &raw const effect_node,
                    {
                        string::ctor_0(t_4.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                    &raw const (*this).effect_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &raw const control_node,
                    {
                        string::ctor_0(t_5.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    },
                    &raw const (*this).control_matcher_,
                    listener,
                )
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).effect_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).index_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).base_matcher_);
        Matcher::<MachineType, MachineType>::testing_dtor_9f0ac(&raw mut (*this).rep_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUnalignedLoadMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher_: Matcher<MachineType, MachineType>,
    pub base_matcher_: Matcher<*mut Node, *mut Node>,
    pub index_matcher_: Matcher<*mut Node, *mut Node>,
    pub effect_matcher_: Matcher<*mut Node, *mut Node>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUnalignedLoadMatcher_vtable {
    pub destroy: unsafe fn(*mut IsUnalignedLoadMatcher),
    pub delete: unsafe fn(*mut IsUnalignedLoadMatcher),
    pub DescribeTo: unsafe fn(*const IsUnalignedLoadMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsUnalignedLoadMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsUnalignedLoadMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsUnalignedLoadMatcher_VTABLE: rt::Const<(rt::VTable<IsUnalignedLoadMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsUnalignedLoadMatcher_vtable {
            destroy: IsUnalignedLoadMatcher::dtor,
            delete: |p0| unsafe {
                IsUnalignedLoadMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsUnalignedLoadMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsUnalignedLoadMatcher::MatchAndExplain,
        },
    },));

impl IsUnalignedLoadMatcher {
    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose rep (".as_ptr());
        MatcherBase::<MachineType, MachineType>::internal_DescribeTo_ostream_ptr_const_87c54(
            &raw const (*this).rep_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), base (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).base_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), index (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).index_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), effect (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).effect_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        rep_matcher: *const Matcher<MachineType, MachineType>,
        base_matcher: *const Matcher<*mut Node, *mut Node>,
        index_matcher: *const Matcher<*mut Node, *mut Node>,
        effect_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcode::kUnalignedLoad);
        *(this as *mut *const rt::Table) = &raw const IsUnalignedLoadMatcher_VTABLE.0.0.slots as *const rt::Table;
        (*this).rep_matcher_ = Matcher::<MachineType, MachineType>::new_Matcher_MachineType_ref(rep_matcher);
        (*this).base_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(base_matcher);
        (*this).index_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(index_matcher);
        (*this).effect_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(effect_matcher);
        (*this).control_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher);
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        let mut effect_node: *mut Node = std::ptr::null_mut::<Node>();
        let mut control_node: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::FirstEffectIndex(node) < Node::InputCount(node) {
            effect_node = NodeProperties::GetEffectInput(node, 0);
        }
        if NodeProperties::FirstControlIndex(node) < Node::InputCount(node) {
            control_node = NodeProperties::GetControlInput(node, 0);
        }
        let rep: MachineType = if IrOpcode::kLoadFromObject == Node::opcode(node) {
            (*ObjectAccessOf(Node::op(node))).machine_type
        } else {
            LoadRepresentationOf(Node::op(node))
        };
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
                && PrintMatchAndExplain_MachineType(
                    &raw const rep,
                    {
                        string::ctor_0(t_1.p(), c"rep".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_1.live()
                    },
                    &raw const (*this).rep_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &NodeProperties::GetValueInput(node, 0),
                    {
                        string::ctor_0(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    &raw const (*this).base_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &NodeProperties::GetValueInput(node, 1),
                    {
                        string::ctor_0(t_3.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    &raw const (*this).index_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &raw const effect_node,
                    {
                        string::ctor_0(t_4.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                    &raw const (*this).effect_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &raw const control_node,
                    {
                        string::ctor_0(t_5.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    },
                    &raw const (*this).control_matcher_,
                    listener,
                )
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).effect_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).index_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).base_matcher_);
        Matcher::<MachineType, MachineType>::testing_dtor_9f0ac(&raw mut (*this).rep_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadFromObjectMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher_: Matcher<MachineType, MachineType>,
    pub base_matcher_: Matcher<*mut Node, *mut Node>,
    pub index_matcher_: Matcher<*mut Node, *mut Node>,
    pub effect_matcher_: Matcher<*mut Node, *mut Node>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadFromObjectMatcher_vtable {
    pub destroy: unsafe fn(*mut IsLoadFromObjectMatcher),
    pub delete: unsafe fn(*mut IsLoadFromObjectMatcher),
    pub DescribeTo: unsafe fn(*const IsLoadFromObjectMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsLoadFromObjectMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsLoadFromObjectMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsLoadFromObjectMatcher_VTABLE: rt::Const<(rt::VTable<IsLoadFromObjectMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsLoadFromObjectMatcher_vtable {
            destroy: IsLoadFromObjectMatcher::dtor,
            delete: |p0| unsafe {
                IsLoadFromObjectMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsLoadFromObjectMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsLoadFromObjectMatcher::MatchAndExplain,
        },
    },));

impl IsLoadFromObjectMatcher {
    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose rep (".as_ptr());
        MatcherBase::<MachineType, MachineType>::internal_DescribeTo_ostream_ptr_const_87c54(
            &raw const (*this).rep_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), base (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).base_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), index (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).index_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), effect (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).effect_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        rep_matcher: *const Matcher<MachineType, MachineType>,
        base_matcher: *const Matcher<*mut Node, *mut Node>,
        index_matcher: *const Matcher<*mut Node, *mut Node>,
        effect_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcode::kLoadFromObject);
        *(this as *mut *const rt::Table) = &raw const IsLoadFromObjectMatcher_VTABLE.0.0.slots as *const rt::Table;
        (*this).rep_matcher_ = Matcher::<MachineType, MachineType>::new_Matcher_MachineType_ref(rep_matcher);
        (*this).base_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(base_matcher);
        (*this).index_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(index_matcher);
        (*this).effect_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(effect_matcher);
        (*this).control_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher);
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        let mut effect_node: *mut Node = std::ptr::null_mut::<Node>();
        let mut control_node: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::FirstEffectIndex(node) < Node::InputCount(node) {
            effect_node = NodeProperties::GetEffectInput(node, 0);
        }
        if NodeProperties::FirstControlIndex(node) < Node::InputCount(node) {
            control_node = NodeProperties::GetControlInput(node, 0);
        }
        let rep: MachineType = if IrOpcode::kLoadFromObject == Node::opcode(node) {
            (*ObjectAccessOf(Node::op(node))).machine_type
        } else {
            LoadRepresentationOf(Node::op(node))
        };
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
                && PrintMatchAndExplain_MachineType(
                    &raw const rep,
                    {
                        string::ctor_0(t_1.p(), c"rep".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_1.live()
                    },
                    &raw const (*this).rep_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &NodeProperties::GetValueInput(node, 0),
                    {
                        string::ctor_0(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    &raw const (*this).base_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &NodeProperties::GetValueInput(node, 1),
                    {
                        string::ctor_0(t_3.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    &raw const (*this).index_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &raw const effect_node,
                    {
                        string::ctor_0(t_4.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                    &raw const (*this).effect_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &raw const control_node,
                    {
                        string::ctor_0(t_5.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    },
                    &raw const (*this).control_matcher_,
                    listener,
                )
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).effect_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).index_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).base_matcher_);
        Matcher::<MachineType, MachineType>::testing_dtor_9f0ac(&raw mut (*this).rep_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadImmutableMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher_: Matcher<MachineType, MachineType>,
    pub base_matcher_: Matcher<*mut Node, *mut Node>,
    pub index_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadImmutableMatcher_vtable {
    pub destroy: unsafe fn(*mut IsLoadImmutableMatcher),
    pub delete: unsafe fn(*mut IsLoadImmutableMatcher),
    pub DescribeTo: unsafe fn(*const IsLoadImmutableMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsLoadImmutableMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsLoadImmutableMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsLoadImmutableMatcher_VTABLE: rt::Const<(rt::VTable<IsLoadImmutableMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsLoadImmutableMatcher_vtable {
            destroy: IsLoadImmutableMatcher::dtor,
            delete: |p0| unsafe {
                IsLoadImmutableMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsLoadImmutableMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsLoadImmutableMatcher::MatchAndExplain,
        },
    },));

impl IsLoadImmutableMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).index_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).base_matcher_);
        Matcher::<MachineType, MachineType>::testing_dtor_9f0ac(&raw mut (*this).rep_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        rep_matcher: *const Matcher<MachineType, MachineType>,
        base_matcher: *const Matcher<*mut Node, *mut Node>,
        index_matcher: *const Matcher<*mut Node, *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcode::kLoadImmutable),
            rep_matcher_: Matcher::<MachineType, MachineType>::new_Matcher_MachineType_ref(rep_matcher),
            base_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(base_matcher),
            index_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(index_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IsLoadImmutableMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose rep (".as_ptr());
        MatcherBase::<MachineType, MachineType>::internal_DescribeTo_ostream_ptr_const_87c54(
            &raw const (*this).rep_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), base (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).base_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and index (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).index_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        let rep = LoadRepresentationOf(Node::op(node));
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
                && PrintMatchAndExplain_MachineType(
                    &raw const rep,
                    {
                        string::ctor_0(t_1.p(), c"rep".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_1.live()
                    },
                    &raw const (*this).rep_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &NodeProperties::GetValueInput(node, 0),
                    {
                        string::ctor_0(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    &raw const (*this).base_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &NodeProperties::GetValueInput(node, 1),
                    {
                        string::ctor_0(t_3.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    &raw const (*this).index_matcher_,
                    listener,
                )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher_: Matcher<StoreRepresentation, StoreRepresentation>,
    pub base_matcher_: Matcher<*mut Node, *mut Node>,
    pub index_matcher_: Matcher<*mut Node, *mut Node>,
    pub value_matcher_: Matcher<*mut Node, *mut Node>,
    pub effect_matcher_: Matcher<*mut Node, *mut Node>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreMatcher_vtable {
    pub destroy: unsafe fn(*mut IsStoreMatcher),
    pub delete: unsafe fn(*mut IsStoreMatcher),
    pub DescribeTo: unsafe fn(*const IsStoreMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsStoreMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsStoreMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsStoreMatcher_VTABLE: rt::Const<(rt::VTable<IsStoreMatcher_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsStoreMatcher_vtable {
        destroy: IsStoreMatcher::dtor,
        delete: |p0| unsafe {
            IsStoreMatcher::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: IsStoreMatcher::DescribeTo,
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: IsStoreMatcher::MatchAndExplain,
    },
},));

impl IsStoreMatcher {
    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose rep (".as_ptr());
        MatcherBase::<StoreRepresentation, StoreRepresentation>::internal_DescribeTo_ostream_ptr_const_c0d37(
            &raw const (*this).rep_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), base (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).base_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), index (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).index_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), value (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).value_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), effect (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).effect_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        rep_matcher: *const Matcher<StoreRepresentation, StoreRepresentation>,
        base_matcher: *const Matcher<*mut Node, *mut Node>,
        index_matcher: *const Matcher<*mut Node, *mut Node>,
        value_matcher: *const Matcher<*mut Node, *mut Node>,
        effect_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcode::kStore);
        *(this as *mut *const rt::Table) = &raw const IsStoreMatcher_VTABLE.0.0.slots as *const rt::Table;
        (*this).rep_matcher_ =
            Matcher::<StoreRepresentation, StoreRepresentation>::new_Matcher_StoreRepresentation_ref(rep_matcher);
        (*this).base_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(base_matcher);
        (*this).index_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(index_matcher);
        (*this).value_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(value_matcher);
        (*this).effect_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(effect_matcher);
        (*this).control_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher);
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        let mut effect_node: *mut Node = std::ptr::null_mut::<Node>();
        let mut control_node: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::FirstEffectIndex(node) < Node::InputCount(node) {
            effect_node = NodeProperties::GetEffectInput(node, 0);
        }
        if NodeProperties::FirstControlIndex(node) < Node::InputCount(node) {
            control_node = NodeProperties::GetControlInput(node, 0);
        }
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            rt::temp!(t_6, string);
            TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
                && PrintMatchAndExplain_StoreRepresentation(
                    OpParameter::<
                        StoreRepresentation,
                        compiler_OpEqualTo_686cf<StoreRepresentation>,
                        compiler_OpHash_b52b5<StoreRepresentation>,
                    >(Node::op(node)),
                    {
                        string::ctor_0(t_1.p(), c"rep".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_1.live()
                    },
                    &raw const (*this).rep_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &NodeProperties::GetValueInput(node, 0),
                    {
                        string::ctor_0(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    &raw const (*this).base_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &NodeProperties::GetValueInput(node, 1),
                    {
                        string::ctor_0(t_3.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    &raw const (*this).index_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &NodeProperties::GetValueInput(node, 2),
                    {
                        string::ctor_0(t_4.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                    &raw const (*this).value_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &raw const effect_node,
                    {
                        string::ctor_0(t_5.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    },
                    &raw const (*this).effect_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &raw const control_node,
                    {
                        string::ctor_0(t_6.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    },
                    &raw const (*this).control_matcher_,
                    listener,
                )
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).effect_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).value_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).index_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).base_matcher_);
        Matcher::<StoreRepresentation, StoreRepresentation>::testing_dtor_9f932(&raw mut (*this).rep_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUnalignedStoreMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher_: Matcher<MachineRepresentation, MachineRepresentation>,
    pub base_matcher_: Matcher<*mut Node, *mut Node>,
    pub index_matcher_: Matcher<*mut Node, *mut Node>,
    pub value_matcher_: Matcher<*mut Node, *mut Node>,
    pub effect_matcher_: Matcher<*mut Node, *mut Node>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUnalignedStoreMatcher_vtable {
    pub destroy: unsafe fn(*mut IsUnalignedStoreMatcher),
    pub delete: unsafe fn(*mut IsUnalignedStoreMatcher),
    pub DescribeTo: unsafe fn(*const IsUnalignedStoreMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsUnalignedStoreMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsUnalignedStoreMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsUnalignedStoreMatcher_VTABLE: rt::Const<(rt::VTable<IsUnalignedStoreMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsUnalignedStoreMatcher_vtable {
            destroy: IsUnalignedStoreMatcher::dtor,
            delete: |p0| unsafe {
                IsUnalignedStoreMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsUnalignedStoreMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsUnalignedStoreMatcher::MatchAndExplain,
        },
    },));

impl IsUnalignedStoreMatcher {
    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose rep (".as_ptr());
        MatcherBase::<u8, u8>::internal_DescribeTo_ostream_ptr_const_08f95(&raw const (*this).rep_matcher_.base, os);
        op_shl_char_traits_i8_i8_ptr(os, c"), base (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).base_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), index (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).index_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), value (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).value_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), effect (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).effect_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        rep_matcher: *const Matcher<MachineRepresentation, MachineRepresentation>,
        base_matcher: *const Matcher<*mut Node, *mut Node>,
        index_matcher: *const Matcher<*mut Node, *mut Node>,
        value_matcher: *const Matcher<*mut Node, *mut Node>,
        effect_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcode::kUnalignedStore);
        *(this as *mut *const rt::Table) = &raw const IsUnalignedStoreMatcher_VTABLE.0.0.slots as *const rt::Table;
        (*this).rep_matcher_ =
            Matcher::<MachineRepresentation, MachineRepresentation>::new_Matcher_MachineRepresentation_ref(rep_matcher);
        (*this).base_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(base_matcher);
        (*this).index_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(index_matcher);
        (*this).value_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(value_matcher);
        (*this).effect_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(effect_matcher);
        (*this).control_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher);
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        let mut effect_node: *mut Node = std::ptr::null_mut::<Node>();
        let mut control_node: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::FirstEffectIndex(node) < Node::InputCount(node) {
            effect_node = NodeProperties::GetEffectInput(node, 0);
        }
        if NodeProperties::FirstControlIndex(node) < Node::InputCount(node) {
            control_node = NodeProperties::GetControlInput(node, 0);
        }
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            rt::temp!(t_6, string);
            TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
                && PrintMatchAndExplain_MachineRepresentation(
                    OpParameter::<MachineRepresentation, compiler_OpEqualTo_686cf<u8>, compiler_OpHash_b52b5<u8>>(
                        Node::op(node),
                    ),
                    {
                        string::ctor_0(t_1.p(), c"rep".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_1.live()
                    },
                    &raw const (*this).rep_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &NodeProperties::GetValueInput(node, 0),
                    {
                        string::ctor_0(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    &raw const (*this).base_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &NodeProperties::GetValueInput(node, 1),
                    {
                        string::ctor_0(t_3.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    &raw const (*this).index_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &NodeProperties::GetValueInput(node, 2),
                    {
                        string::ctor_0(t_4.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                    &raw const (*this).value_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &raw const effect_node,
                    {
                        string::ctor_0(t_5.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    },
                    &raw const (*this).effect_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &raw const control_node,
                    {
                        string::ctor_0(t_6.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    },
                    &raw const (*this).control_matcher_,
                    listener,
                )
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).effect_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).value_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).index_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).base_matcher_);
        Matcher::<MachineRepresentation, MachineRepresentation>::testing_dtor_f0842(&raw mut (*this).rep_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreToObjectMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher_: Matcher<ObjectAccess, ObjectAccess>,
    pub base_matcher_: Matcher<*mut Node, *mut Node>,
    pub index_matcher_: Matcher<*mut Node, *mut Node>,
    pub value_matcher_: Matcher<*mut Node, *mut Node>,
    pub effect_matcher_: Matcher<*mut Node, *mut Node>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreToObjectMatcher_vtable {
    pub destroy: unsafe fn(*mut IsStoreToObjectMatcher),
    pub delete: unsafe fn(*mut IsStoreToObjectMatcher),
    pub DescribeTo: unsafe fn(*const IsStoreToObjectMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsStoreToObjectMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsStoreToObjectMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsStoreToObjectMatcher_VTABLE: rt::Const<(rt::VTable<IsStoreToObjectMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsStoreToObjectMatcher_vtable {
            destroy: IsStoreToObjectMatcher::dtor,
            delete: |p0| unsafe {
                IsStoreToObjectMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsStoreToObjectMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsStoreToObjectMatcher::MatchAndExplain,
        },
    },));

impl IsStoreToObjectMatcher {
    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose rep (".as_ptr());
        MatcherBase::<ObjectAccess, ObjectAccess>::internal_DescribeTo_ostream_ptr_const_5eb74(
            &raw const (*this).rep_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), base (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).base_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), index (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).index_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), value (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).value_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), effect (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).effect_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        rep_matcher: *const Matcher<ObjectAccess, ObjectAccess>,
        base_matcher: *const Matcher<*mut Node, *mut Node>,
        index_matcher: *const Matcher<*mut Node, *mut Node>,
        value_matcher: *const Matcher<*mut Node, *mut Node>,
        effect_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcode::kStoreToObject);
        *(this as *mut *const rt::Table) = &raw const IsStoreToObjectMatcher_VTABLE.0.0.slots as *const rt::Table;
        (*this).rep_matcher_ = Matcher::<ObjectAccess, ObjectAccess>::new_Matcher_ObjectAccess_ref(rep_matcher);
        (*this).base_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(base_matcher);
        (*this).index_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(index_matcher);
        (*this).value_matcher_ = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(value_matcher);
        (*this).effect_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(effect_matcher);
        (*this).control_matcher_ =
            Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher);
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        let mut effect_node: *mut Node = std::ptr::null_mut::<Node>();
        let mut control_node: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::FirstEffectIndex(node) < Node::InputCount(node) {
            effect_node = NodeProperties::GetEffectInput(node, 0);
        }
        if NodeProperties::FirstControlIndex(node) < Node::InputCount(node) {
            control_node = NodeProperties::GetControlInput(node, 0);
        }
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            rt::temp!(t_6, string);
            TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
                && PrintMatchAndExplain_ObjectAccess(
                    OpParameter::<
                        ObjectAccess,
                        compiler_OpEqualTo_686cf<ObjectAccess>,
                        compiler_OpHash_b52b5<ObjectAccess>,
                    >(Node::op(node)),
                    {
                        string::ctor_0(t_1.p(), c"rep".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_1.live()
                    },
                    &raw const (*this).rep_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &NodeProperties::GetValueInput(node, 0),
                    {
                        string::ctor_0(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    &raw const (*this).base_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &NodeProperties::GetValueInput(node, 1),
                    {
                        string::ctor_0(t_3.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    &raw const (*this).index_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &NodeProperties::GetValueInput(node, 2),
                    {
                        string::ctor_0(t_4.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                    &raw const (*this).value_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &raw const effect_node,
                    {
                        string::ctor_0(t_5.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    },
                    &raw const (*this).effect_matcher_,
                    listener,
                )
                && PrintMatchAndExplain_Node_ptr(
                    &raw const control_node,
                    {
                        string::ctor_0(t_6.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    },
                    &raw const (*this).control_matcher_,
                    listener,
                )
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).effect_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).value_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).index_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).base_matcher_);
        Matcher::<ObjectAccess, ObjectAccess>::testing_dtor_5d4e3(&raw mut (*this).rep_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStackSlotMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher_: Matcher<StackSlotRepresentation, StackSlotRepresentation>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStackSlotMatcher_vtable {
    pub destroy: unsafe fn(*mut IsStackSlotMatcher),
    pub delete: unsafe fn(*mut IsStackSlotMatcher),
    pub DescribeTo: unsafe fn(*const IsStackSlotMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsStackSlotMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsStackSlotMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsStackSlotMatcher_VTABLE: rt::Const<(rt::VTable<IsStackSlotMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsStackSlotMatcher_vtable {
            destroy: IsStackSlotMatcher::dtor,
            delete: |p0| unsafe {
                IsStackSlotMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsStackSlotMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsStackSlotMatcher::MatchAndExplain,
        },
    },));

impl IsStackSlotMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<StackSlotRepresentation, StackSlotRepresentation>::testing_dtor_483a0(&raw mut (*this).rep_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(rep_matcher: *const Matcher<StackSlotRepresentation, StackSlotRepresentation>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcode::kStackSlot),
            rep_matcher_:
                Matcher::<StackSlotRepresentation, StackSlotRepresentation>::new_Matcher_StackSlotRepresentation_ref(
                    rep_matcher,
                ),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IsStackSlotMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose rep (".as_ptr());
        MatcherBase::<StackSlotRepresentation, StackSlotRepresentation>::internal_DescribeTo_ostream_ptr_const_4514c(
            &raw const (*this).rep_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_StackSlotRepresentation(
                StackSlotRepresentationOf(Node::op(node)),
                {
                    string::ctor_0(t_1.p(), c"rep".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).rep_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsToNumberMatcher {
    pub base: TestNodeMatcher,
    pub base_matcher_: Matcher<*mut Node, *mut Node>,
    pub context_matcher_: Matcher<*mut Node, *mut Node>,
    pub effect_matcher_: Matcher<*mut Node, *mut Node>,
    pub control_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsToNumberMatcher_vtable {
    pub destroy: unsafe fn(*mut IsToNumberMatcher),
    pub delete: unsafe fn(*mut IsToNumberMatcher),
    pub DescribeTo: unsafe fn(*const IsToNumberMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsToNumberMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsToNumberMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsToNumberMatcher_VTABLE: rt::Const<(rt::VTable<IsToNumberMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsToNumberMatcher_vtable {
            destroy: IsToNumberMatcher::dtor,
            delete: |p0| unsafe {
                IsToNumberMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsToNumberMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsToNumberMatcher::MatchAndExplain,
        },
    },));

impl IsToNumberMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).control_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).effect_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).context_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).base_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        base_matcher: *const Matcher<*mut Node, *mut Node>,
        context_matcher: *const Matcher<*mut Node, *mut Node>,
        effect_matcher: *const Matcher<*mut Node, *mut Node>,
        control_matcher: *const Matcher<*mut Node, *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcode::kJSToNumber),
            base_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(base_matcher),
            context_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(context_matcher),
            effect_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(effect_matcher),
            control_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(control_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IsToNumberMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose base (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).base_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), context (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).context_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c"), effect (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).effect_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and control (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).control_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 0),
                {
                    string::ctor_0(t_1.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).base_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetContextInput(node),
                {
                    string::ctor_0(t_2.p(), c"context".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).context_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetEffectInput(node, 0),
                {
                    string::ctor_0(t_3.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).effect_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetControlInput(node, 0),
                {
                    string::ctor_0(t_4.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).control_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadContextNoCellMatcher {
    pub base: TestNodeMatcher,
    pub access_matcher_: Matcher<ContextAccess, ContextAccess>,
    pub context_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadContextNoCellMatcher_vtable {
    pub destroy: unsafe fn(*mut IsLoadContextNoCellMatcher),
    pub delete: unsafe fn(*mut IsLoadContextNoCellMatcher),
    pub DescribeTo: unsafe fn(*const IsLoadContextNoCellMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsLoadContextNoCellMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsLoadContextNoCellMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsLoadContextNoCellMatcher_VTABLE: rt::Const<(rt::VTable<IsLoadContextNoCellMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsLoadContextNoCellMatcher_vtable {
            destroy: IsLoadContextNoCellMatcher::dtor,
            delete: |p0| unsafe {
                IsLoadContextNoCellMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsLoadContextNoCellMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsLoadContextNoCellMatcher::MatchAndExplain,
        },
    },));

impl IsLoadContextNoCellMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).context_matcher_);
        Matcher::<ContextAccess, ContextAccess>::testing_dtor_5b1d6(&raw mut (*this).access_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        access_matcher: *const Matcher<ContextAccess, ContextAccess>,
        context_matcher: *const Matcher<*mut Node, *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcode::kJSLoadContextNoCell),
            access_matcher_: Matcher::<ContextAccess, ContextAccess>::new_Matcher_ContextAccess_ref(access_matcher),
            context_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(context_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IsLoadContextNoCellMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose access (".as_ptr());
        MatcherBase::<ContextAccess, ContextAccess>::internal_DescribeTo_ostream_ptr_const_2f6b9(
            &raw const (*this).access_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and context (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).context_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_ContextAccess(
                ContextAccessOf(Node::op(node)),
                {
                    string::ctor_0(t_1.p(), c"access".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).access_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetContextInput(node),
                {
                    string::ctor_0(t_2.p(), c"context".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).context_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsQuadopMatcher {
    pub base: TestNodeMatcher,
    pub a_matcher_: Matcher<*mut Node, *mut Node>,
    pub b_matcher_: Matcher<*mut Node, *mut Node>,
    pub c_matcher_: Matcher<*mut Node, *mut Node>,
    pub d_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsQuadopMatcher_vtable {
    pub destroy: unsafe fn(*mut IsQuadopMatcher),
    pub delete: unsafe fn(*mut IsQuadopMatcher),
    pub DescribeTo: unsafe fn(*const IsQuadopMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsQuadopMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsQuadopMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsQuadopMatcher_VTABLE: rt::Const<(rt::VTable<IsQuadopMatcher_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsQuadopMatcher_vtable {
        destroy: IsQuadopMatcher::dtor,
        delete: |p0| unsafe {
            IsQuadopMatcher::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: IsQuadopMatcher::DescribeTo,
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: IsQuadopMatcher::MatchAndExplain,
    },
},));

impl IsQuadopMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).d_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).c_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).b_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).a_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        opcode: IrOpcode_Value,
        a_matcher: *const Matcher<*mut Node, *mut Node>,
        b_matcher: *const Matcher<*mut Node, *mut Node>,
        c_matcher: *const Matcher<*mut Node, *mut Node>,
        d_matcher: *const Matcher<*mut Node, *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            a_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(a_matcher),
            b_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(b_matcher),
            c_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(c_matcher),
            d_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(d_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IsQuadopMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose a (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).a_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and b (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).b_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and c (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).c_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and d (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).d_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 0),
                {
                    string::ctor_0(t_1.p(), c"a".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).a_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 1),
                {
                    string::ctor_0(t_2.p(), c"b".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).b_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 2),
                {
                    string::ctor_0(t_3.p(), c"c".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).c_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 3),
                {
                    string::ctor_0(t_4.p(), c"d".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).d_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTernopMatcher {
    pub base: TestNodeMatcher,
    pub lhs_matcher_: Matcher<*mut Node, *mut Node>,
    pub mid_matcher_: Matcher<*mut Node, *mut Node>,
    pub rhs_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTernopMatcher_vtable {
    pub destroy: unsafe fn(*mut IsTernopMatcher),
    pub delete: unsafe fn(*mut IsTernopMatcher),
    pub DescribeTo: unsafe fn(*const IsTernopMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsTernopMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsTernopMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsTernopMatcher_VTABLE: rt::Const<(rt::VTable<IsTernopMatcher_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsTernopMatcher_vtable {
        destroy: IsTernopMatcher::dtor,
        delete: |p0| unsafe {
            IsTernopMatcher::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: IsTernopMatcher::DescribeTo,
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: IsTernopMatcher::MatchAndExplain,
    },
},));

impl IsTernopMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).rhs_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).mid_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).lhs_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        opcode: IrOpcode_Value,
        lhs_matcher: *const Matcher<*mut Node, *mut Node>,
        mid_matcher: *const Matcher<*mut Node, *mut Node>,
        rhs_matcher: *const Matcher<*mut Node, *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            lhs_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(lhs_matcher),
            mid_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(mid_matcher),
            rhs_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(rhs_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IsTernopMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose lhs (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).lhs_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and mid (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).mid_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and rhs (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).rhs_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 0),
                {
                    string::ctor_0(t_1.p(), c"lhs".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).lhs_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 1),
                {
                    string::ctor_0(t_2.p(), c"mid".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).mid_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 2),
                {
                    string::ctor_0(t_3.p(), c"rhs".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).rhs_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsBinopMatcher {
    pub base: TestNodeMatcher,
    pub lhs_matcher_: Matcher<*mut Node, *mut Node>,
    pub rhs_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsBinopMatcher_vtable {
    pub destroy: unsafe fn(*mut IsBinopMatcher),
    pub delete: unsafe fn(*mut IsBinopMatcher),
    pub DescribeTo: unsafe fn(*const IsBinopMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsBinopMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsBinopMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsBinopMatcher_VTABLE: rt::Const<(rt::VTable<IsBinopMatcher_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsBinopMatcher_vtable {
        destroy: IsBinopMatcher::dtor,
        delete: |p0| unsafe {
            IsBinopMatcher::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: IsBinopMatcher::DescribeTo,
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: IsBinopMatcher::MatchAndExplain,
    },
},));

impl IsBinopMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).rhs_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).lhs_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        opcode: IrOpcode_Value,
        lhs_matcher: *const Matcher<*mut Node, *mut Node>,
        rhs_matcher: *const Matcher<*mut Node, *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            lhs_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(lhs_matcher),
            rhs_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(rhs_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IsBinopMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose lhs (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).lhs_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and rhs (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).rhs_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 0),
                {
                    string::ctor_0(t_1.p(), c"lhs".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).lhs_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 1),
                {
                    string::ctor_0(t_2.p(), c"rhs".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).rhs_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStringConcatMatcher {
    pub base: TestNodeMatcher,
    pub length_matcher_: Matcher<*mut Node, *mut Node>,
    pub lhs_matcher_: Matcher<*mut Node, *mut Node>,
    pub rhs_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStringConcatMatcher_vtable {
    pub destroy: unsafe fn(*mut IsStringConcatMatcher),
    pub delete: unsafe fn(*mut IsStringConcatMatcher),
    pub DescribeTo: unsafe fn(*const IsStringConcatMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsStringConcatMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsStringConcatMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsStringConcatMatcher_VTABLE: rt::Const<(rt::VTable<IsStringConcatMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsStringConcatMatcher_vtable {
            destroy: IsStringConcatMatcher::dtor,
            delete: |p0| unsafe {
                IsStringConcatMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsStringConcatMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsStringConcatMatcher::MatchAndExplain,
        },
    },));

impl IsStringConcatMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).rhs_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).lhs_matcher_);
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).length_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        length_matcher: *const Matcher<*mut Node, *mut Node>,
        lhs_matcher: *const Matcher<*mut Node, *mut Node>,
        rhs_matcher: *const Matcher<*mut Node, *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcode::kStringConcat),
            length_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(length_matcher),
            lhs_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(lhs_matcher),
            rhs_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(rhs_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IsStringConcatMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose length (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).length_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and lhs (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).lhs_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c") and rhs (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).rhs_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 0),
                {
                    string::ctor_0(t_1.p(), c"length".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).length_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 1),
                {
                    string::ctor_0(t_2.p(), c"lhs".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).lhs_matcher_,
                listener,
            )
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 2),
                {
                    string::ctor_0(t_3.p(), c"rhs".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).rhs_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUnopMatcher {
    pub base: TestNodeMatcher,
    pub input_matcher_: Matcher<*mut Node, *mut Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUnopMatcher_vtable {
    pub destroy: unsafe fn(*mut IsUnopMatcher),
    pub delete: unsafe fn(*mut IsUnopMatcher),
    pub DescribeTo: unsafe fn(*const IsUnopMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsUnopMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsUnopMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsUnopMatcher_VTABLE: rt::Const<(rt::VTable<IsUnopMatcher_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsUnopMatcher_vtable {
        destroy: IsUnopMatcher::dtor,
        delete: |p0| unsafe {
            IsUnopMatcher::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: IsUnopMatcher::DescribeTo,
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: IsUnopMatcher::MatchAndExplain,
    },
},));

impl IsUnopMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).input_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcode_Value, input_matcher: *const Matcher<*mut Node, *mut Node>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            input_matcher_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(input_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IsUnopMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::DescribeTo(this as *const TestNodeMatcher, os);
        op_shl_char_traits_i8_i8_ptr(os, c" whose input (".as_ptr());
        MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
            &raw const (*this).input_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_Node_ptr(
                &NodeProperties::GetValueInput(node, 0),
                {
                    string::ctor_0(t_1.p(), c"input".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).input_matcher_,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsParameterMatcher {
    pub base: TestNodeMatcher,
    pub index_matcher_: Matcher_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsParameterMatcher_vtable {
    pub destroy: unsafe fn(*mut IsParameterMatcher),
    pub delete: unsafe fn(*mut IsParameterMatcher),
    pub DescribeTo: unsafe fn(*const IsParameterMatcher, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsParameterMatcher, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsParameterMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IsParameterMatcher_VTABLE: rt::Const<(rt::VTable<IsParameterMatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsParameterMatcher_vtable {
            destroy: IsParameterMatcher::dtor,
            delete: |p0| unsafe {
                IsParameterMatcher::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsParameterMatcher::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: IsParameterMatcher::MatchAndExplain,
        },
    },));

impl IsParameterMatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Matcher_i32::dtor(&raw mut (*this).index_matcher_);
        TestNodeMatcher::dtor(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(index_matcher: *const Matcher_i32) -> Self {
        let mut this =
            Self { base: TestNodeMatcher::new(IrOpcode::kParameter), index_matcher_: Matcher_i32::new(index_matcher) };
        *(&raw mut this as *mut *const rt::Table) = &raw const IsParameterMatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(os, c"is a Parameter node with index(".as_ptr());
        MatcherBase::<i32, i32>::internal_DescribeTo_ostream_ptr_const_a6d1b(
            &raw const (*this).index_matcher_.base,
            os,
        );
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t_1, string);
        TestNodeMatcher::MatchAndExplain(this as *const TestNodeMatcher, node, listener)
            && PrintMatchAndExplain_i32(
                &ParameterIndexOf(Node::op(node)),
                {
                    string::ctor_0(t_1.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                &raw const (*this).index_matcher_,
                listener,
            )
    }
}

pub unsafe fn IsDead(ret: *mut Matcher<*mut Node, *mut Node>) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<TestNodeMatcher>()) as *mut TestNodeMatcher,
            TestNodeMatcher::new(IrOpcode::kDead),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsUnreachable(ret: *mut Matcher<*mut Node, *mut Node>) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<TestNodeMatcher>()) as *mut TestNodeMatcher,
            TestNodeMatcher::new(IrOpcode::kUnreachable),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsThrow(ret: *mut Matcher<*mut Node, *mut Node>) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<TestNodeMatcher>()) as *mut TestNodeMatcher,
            TestNodeMatcher::new(IrOpcode::kThrow),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsStart(ret: *mut Matcher<*mut Node, *mut Node>) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<TestNodeMatcher>()) as *mut TestNodeMatcher,
            TestNodeMatcher::new(IrOpcode::kStart),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsEnd(ret: *mut Matcher<*mut Node, *mut Node>, control0_matcher: *const Matcher<*mut Node, *mut Node>) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsControl1Matcher>()) as *mut IsControl1Matcher,
            IsControl1Matcher::new(IrOpcode::kEnd, control0_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsEnd_Matcher_Node_ptr_ref_Matcher_Node_ptr_ref(
    ret: *mut Matcher<*mut Node, *mut Node>,
    control0_matcher: *const Matcher<*mut Node, *mut Node>,
    control1_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsControl2Matcher>()) as *mut IsControl2Matcher,
            IsControl2Matcher::new(IrOpcode::kEnd, control0_matcher, control1_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsEnd_Matcher_Node_ptr_ref_Matcher_Node_ptr_ref_Match(
    ret: *mut Matcher<*mut Node, *mut Node>,
    control0_matcher: *const Matcher<*mut Node, *mut Node>,
    control1_matcher: *const Matcher<*mut Node, *mut Node>,
    control2_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsControl3Matcher>()) as *mut IsControl3Matcher,
            IsControl3Matcher::new(IrOpcode::kEnd, control0_matcher, control1_matcher, control2_matcher),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsBranch(
    ret: *mut Matcher<*mut Node, *mut Node>,
    value_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBranchMatcher>()) as *mut IsBranchMatcher,
            IsBranchMatcher::new(value_matcher, control_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsMerge(
    ret: *mut Matcher<*mut Node, *mut Node>,
    control0_matcher: *const Matcher<*mut Node, *mut Node>,
    control1_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsControl2Matcher>()) as *mut IsControl2Matcher,
            IsControl2Matcher::new(IrOpcode::kMerge, control0_matcher, control1_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsMerge_Matcher_Node_ptr_ref(
    ret: *mut Matcher<*mut Node, *mut Node>,
    control0_matcher: *const Matcher<*mut Node, *mut Node>,
    control1_matcher: *const Matcher<*mut Node, *mut Node>,
    control2_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsControl3Matcher>()) as *mut IsControl3Matcher,
            IsControl3Matcher::new(IrOpcode::kMerge, control0_matcher, control1_matcher, control2_matcher),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsLoop(
    ret: *mut Matcher<*mut Node, *mut Node>,
    control0_matcher: *const Matcher<*mut Node, *mut Node>,
    control1_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsControl2Matcher>()) as *mut IsControl2Matcher,
            IsControl2Matcher::new(IrOpcode::kLoop, control0_matcher, control1_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsLoop_Matcher_Node_ptr_ref(
    ret: *mut Matcher<*mut Node, *mut Node>,
    control0_matcher: *const Matcher<*mut Node, *mut Node>,
    control1_matcher: *const Matcher<*mut Node, *mut Node>,
    control2_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsControl3Matcher>()) as *mut IsControl3Matcher,
            IsControl3Matcher::new(IrOpcode::kLoop, control0_matcher, control1_matcher, control2_matcher),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsLoopExitValue(
    ret: *mut Matcher<*mut Node, *mut Node>,
    rep_matcher: *mut Matcher<MachineRepresentation, MachineRepresentation>,
    value_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsLoopExitValueMatcher>()) as *mut IsLoopExitValueMatcher,
            IsLoopExitValueMatcher::new(rep_matcher, value_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsIfTrue(ret: *mut Matcher<*mut Node, *mut Node>, control_matcher: *const Matcher<*mut Node, *mut Node>) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsControl1Matcher>()) as *mut IsControl1Matcher,
            IsControl1Matcher::new(IrOpcode::kIfTrue, control_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsIfFalse(
    ret: *mut Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsControl1Matcher>()) as *mut IsControl1Matcher,
            IsControl1Matcher::new(IrOpcode::kIfFalse, control_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsIfSuccess(
    ret: *mut Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsControl1Matcher>()) as *mut IsControl1Matcher,
            IsControl1Matcher::new(IrOpcode::kIfSuccess, control_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsSwitch(
    ret: *mut Matcher<*mut Node, *mut Node>,
    value_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsSwitchMatcher>()) as *mut IsSwitchMatcher,
            IsSwitchMatcher::new(value_matcher, control_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsIfValue(
    ret: *mut Matcher<*mut Node, *mut Node>,
    value_matcher: *const Matcher<IfValueParameters, IfValueParameters>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsIfValueMatcher>()) as *mut IsIfValueMatcher,
            IsIfValueMatcher::new(value_matcher, control_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsIfDefault(
    ret: *mut Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsControl1Matcher>()) as *mut IsControl1Matcher,
            IsControl1Matcher::new(IrOpcode::kIfDefault, control_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsBeginRegion(
    ret: *mut Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBeginRegionMatcher>()) as *mut IsBeginRegionMatcher,
            IsBeginRegionMatcher::new(effect_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsFinishRegion(
    ret: *mut Matcher<*mut Node, *mut Node>,
    value_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsFinishRegionMatcher>()) as *mut IsFinishRegionMatcher,
            IsFinishRegionMatcher::new(value_matcher, effect_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsReturn(
    ret: *mut Matcher<*mut Node, *mut Node>,
    value_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsReturnMatcher>()) as *mut IsReturnMatcher;
    IsReturnMatcher::ctor(p_1, value_matcher, effect_matcher, control_matcher);
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsReturn2(
    ret: *mut Matcher<*mut Node, *mut Node>,
    value_matcher: *const Matcher<*mut Node, *mut Node>,
    value2_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsReturnMatcher>()) as *mut IsReturnMatcher,
            IsReturnMatcher::new(value_matcher, value2_matcher, effect_matcher, control_matcher),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsTerminate(
    ret: *mut Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsTerminateMatcher>()) as *mut IsTerminateMatcher,
            IsTerminateMatcher::new(effect_matcher, control_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsTypeGuard(
    ret: *mut Matcher<*mut Node, *mut Node>,
    value_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsTypeGuardMatcher>()) as *mut IsTypeGuardMatcher,
            IsTypeGuardMatcher::new(value_matcher, control_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsExternalConstant(
    ret: *mut Matcher<*mut Node, *mut Node>,
    value_matcher: *const Matcher<ExternalReference, ExternalReference>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsConstantMatcher_ExternalReference>())
                as *mut IsConstantMatcher_ExternalReference,
            IsConstantMatcher_ExternalReference::new_Matcher_ExternalReference_ref(
                IrOpcode::kExternalConstant,
                value_matcher,
            ),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsHeapConstant(ret: *mut Matcher<*mut Node, *mut Node>, value: Handle<HeapObject>) {
    {
        rt::temp!(t_2, Matcher_Handle_HeapObject);
        MakeMatcher_Node_ptr(
            ret,
            &raw const (*rt::new_at(
                rt::operator_new(size_of::<IsConstantMatcher_Handle_HeapObject>())
                    as *mut IsConstantMatcher_Handle_HeapObject,
                IsConstantMatcher_Handle_HeapObject::new_Matcher_Handle_HeapObject_ref(IrOpcode::kHeapConstant, {
                    Matcher_Handle_HeapObject::ctor_Handle_HeapObject(t_2.p(), value);
                    t_2.live()
                }),
            ))
            .base
            .base,
        );
    }
}

pub unsafe fn IsInt32Constant(ret: *mut Matcher<*mut Node, *mut Node>, value_matcher: *const Matcher_i32) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsConstantMatcher<i32, Matcher_i32>>())
                as *mut IsConstantMatcher<i32, Matcher_i32>,
            IsConstantMatcher::<i32, Matcher_i32>::new_Matcher_i32_ref(IrOpcode::kInt32Constant, value_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsInt64Constant(ret: *mut Matcher<*mut Node, *mut Node>, value_matcher: *const Matcher<isize, isize>) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsConstantMatcher_isize>()) as *mut IsConstantMatcher_isize,
            IsConstantMatcher_isize::new_Matcher_isize_ref(IrOpcode::kInt64Constant, value_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsFloat32Constant(ret: *mut Matcher<*mut Node, *mut Node>, value_matcher: *const Matcher<f32, f32>) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsConstantMatcher_f32>()) as *mut IsConstantMatcher_f32,
            IsConstantMatcher_f32::new(IrOpcode::kFloat32Constant, value_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsFloat64Constant(ret: *mut Matcher<*mut Node, *mut Node>, value_matcher: *const Matcher<f64, f64>) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsFloat64ConstantMatcher>()) as *mut IsFloat64ConstantMatcher,
            IsFloat64ConstantMatcher::new(IrOpcode::kFloat64Constant, value_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberConstant(ret: *mut Matcher<*mut Node, *mut Node>, value_matcher: *const Matcher<f64, f64>) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsConstantMatcher_f64>()) as *mut IsConstantMatcher_f64,
            IsConstantMatcher_f64::new_Matcher_f64_ref(IrOpcode::kNumberConstant, value_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsPointerConstant(ret: *mut Matcher<*mut Node, *mut Node>, value_matcher: *const Matcher<isize, isize>) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsConstantMatcher_isize>()) as *mut IsConstantMatcher_isize,
            IsConstantMatcher_isize::new_Matcher_isize_ref(IrOpcode::kPointerConstant, value_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsSelect(
    ret: *mut Matcher<*mut Node, *mut Node>,
    type_matcher: *const Matcher<MachineRepresentation, MachineRepresentation>,
    value0_matcher: *const Matcher<*mut Node, *mut Node>,
    value1_matcher: *const Matcher<*mut Node, *mut Node>,
    value2_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsSelectMatcher>()) as *mut IsSelectMatcher,
            IsSelectMatcher::new(type_matcher, value0_matcher, value1_matcher, value2_matcher),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsPhi(
    ret: *mut Matcher<*mut Node, *mut Node>,
    type_matcher: *const Matcher<MachineRepresentation, MachineRepresentation>,
    value0_matcher: *const Matcher<*mut Node, *mut Node>,
    value1_matcher: *const Matcher<*mut Node, *mut Node>,
    merge_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsPhiMatcher>()) as *mut IsPhiMatcher,
            IsPhiMatcher::new(type_matcher, value0_matcher, value1_matcher, merge_matcher),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsPhi_Matcher_Node_ptr_ref(
    ret: *mut Matcher<*mut Node, *mut Node>,
    type_matcher: *const Matcher<MachineRepresentation, MachineRepresentation>,
    value0_matcher: *const Matcher<*mut Node, *mut Node>,
    value1_matcher: *const Matcher<*mut Node, *mut Node>,
    value2_matcher: *const Matcher<*mut Node, *mut Node>,
    merge_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsPhi2Matcher>()) as *mut IsPhi2Matcher;
    IsPhi2Matcher::ctor(p_1, type_matcher, value0_matcher, value1_matcher, value2_matcher, merge_matcher);
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsEffectPhi(
    ret: *mut Matcher<*mut Node, *mut Node>,
    effect0_matcher: *const Matcher<*mut Node, *mut Node>,
    effect1_matcher: *const Matcher<*mut Node, *mut Node>,
    merge_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsEffectPhiMatcher>()) as *mut IsEffectPhiMatcher,
            IsEffectPhiMatcher::new(effect0_matcher, effect1_matcher, merge_matcher),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsProjection(
    ret: *mut Matcher<*mut Node, *mut Node>,
    index_matcher: *const Matcher<usize, usize>,
    base_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsProjectionMatcher>()) as *mut IsProjectionMatcher,
            IsProjectionMatcher::new(index_matcher, base_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsCall(
    ret: *mut Matcher<*mut Node, *mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor, *const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let mut value_matchers = vector_Matcher_Node_ptr::new();
    let _value_matchers = rt::guard(&raw mut value_matchers);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value0_matcher);
    let p_1 = rt::operator_new(size_of::<IsCallMatcher>()) as *mut IsCallMatcher;
    IsCallMatcher::ctor(p_1, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn compiler_IsCall_Matcher_const_CallDescriptor_ptr_ref_Matcher_No_8d61d(
    ret: *mut Matcher<*mut Node, *mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor, *const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node, *mut Node>,
    value1_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let mut value_matchers = vector_Matcher_Node_ptr::new();
    let _value_matchers = rt::guard(&raw mut value_matchers);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value0_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value1_matcher);
    let p_1 = rt::operator_new(size_of::<IsCallMatcher>()) as *mut IsCallMatcher;
    IsCallMatcher::ctor(p_1, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn compiler_IsCall_Matcher_const_CallDescriptor_ptr_ref_Matcher_No_23bdd(
    ret: *mut Matcher<*mut Node, *mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor, *const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node, *mut Node>,
    value1_matcher: *const Matcher<*mut Node, *mut Node>,
    value2_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let mut value_matchers = vector_Matcher_Node_ptr::new();
    let _value_matchers = rt::guard(&raw mut value_matchers);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value0_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value1_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value2_matcher);
    let p_1 = rt::operator_new(size_of::<IsCallMatcher>()) as *mut IsCallMatcher;
    IsCallMatcher::ctor(p_1, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn compiler_IsCall_Matcher_const_CallDescriptor_ptr_ref_Matcher_No_5dcb5(
    ret: *mut Matcher<*mut Node, *mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor, *const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node, *mut Node>,
    value1_matcher: *const Matcher<*mut Node, *mut Node>,
    value2_matcher: *const Matcher<*mut Node, *mut Node>,
    value3_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let mut value_matchers = vector_Matcher_Node_ptr::new();
    let _value_matchers = rt::guard(&raw mut value_matchers);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value0_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value1_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value2_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value3_matcher);
    let p_1 = rt::operator_new(size_of::<IsCallMatcher>()) as *mut IsCallMatcher;
    IsCallMatcher::ctor(p_1, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn compiler_IsCall_Matcher_const_CallDescriptor_ptr_ref_Matcher_No_17dcd(
    ret: *mut Matcher<*mut Node, *mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor, *const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node, *mut Node>,
    value1_matcher: *const Matcher<*mut Node, *mut Node>,
    value2_matcher: *const Matcher<*mut Node, *mut Node>,
    value3_matcher: *const Matcher<*mut Node, *mut Node>,
    value4_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let mut value_matchers = vector_Matcher_Node_ptr::new();
    let _value_matchers = rt::guard(&raw mut value_matchers);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value0_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value1_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value2_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value3_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value4_matcher);
    let p_1 = rt::operator_new(size_of::<IsCallMatcher>()) as *mut IsCallMatcher;
    IsCallMatcher::ctor(p_1, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn compiler_IsCall_Matcher_const_CallDescriptor_ptr_ref_Matcher_No_3a4a8(
    ret: *mut Matcher<*mut Node, *mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor, *const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node, *mut Node>,
    value1_matcher: *const Matcher<*mut Node, *mut Node>,
    value2_matcher: *const Matcher<*mut Node, *mut Node>,
    value3_matcher: *const Matcher<*mut Node, *mut Node>,
    value4_matcher: *const Matcher<*mut Node, *mut Node>,
    value5_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let mut value_matchers = vector_Matcher_Node_ptr::new();
    let _value_matchers = rt::guard(&raw mut value_matchers);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value0_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value1_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value2_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value3_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value4_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value5_matcher);
    let p_1 = rt::operator_new(size_of::<IsCallMatcher>()) as *mut IsCallMatcher;
    IsCallMatcher::ctor(p_1, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn compiler_IsCall_Matcher_const_CallDescriptor_ptr_ref_Matcher_No_df2ce(
    ret: *mut Matcher<*mut Node, *mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor, *const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node, *mut Node>,
    value1_matcher: *const Matcher<*mut Node, *mut Node>,
    value2_matcher: *const Matcher<*mut Node, *mut Node>,
    value3_matcher: *const Matcher<*mut Node, *mut Node>,
    value4_matcher: *const Matcher<*mut Node, *mut Node>,
    value5_matcher: *const Matcher<*mut Node, *mut Node>,
    value6_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let mut value_matchers = vector_Matcher_Node_ptr::new();
    let _value_matchers = rt::guard(&raw mut value_matchers);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value0_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value1_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value2_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value3_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value4_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value5_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value6_matcher);
    let p_1 = rt::operator_new(size_of::<IsCallMatcher>()) as *mut IsCallMatcher;
    IsCallMatcher::ctor(p_1, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsTailCall(
    ret: *mut Matcher<*mut Node, *mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor, *const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node, *mut Node>,
    value1_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let mut value_matchers = vector_Matcher_Node_ptr::new();
    let _value_matchers = rt::guard(&raw mut value_matchers);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value0_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value1_matcher);
    let p_1 = rt::operator_new(size_of::<IsTailCallMatcher>()) as *mut IsTailCallMatcher;
    IsTailCallMatcher::ctor(p_1, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn compiler_IsTailCall_Matcher_const_CallDescriptor_ptr_ref_Matcher_No_5dd82(
    ret: *mut Matcher<*mut Node, *mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor, *const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node, *mut Node>,
    value1_matcher: *const Matcher<*mut Node, *mut Node>,
    value2_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let mut value_matchers = vector_Matcher_Node_ptr::new();
    let _value_matchers = rt::guard(&raw mut value_matchers);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value0_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value1_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value2_matcher);
    let p_1 = rt::operator_new(size_of::<IsTailCallMatcher>()) as *mut IsTailCallMatcher;
    IsTailCallMatcher::ctor(p_1, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn compiler_IsTailCall_Matcher_const_CallDescriptor_ptr_ref_Matcher_No_07bc6(
    ret: *mut Matcher<*mut Node, *mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor, *const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node, *mut Node>,
    value1_matcher: *const Matcher<*mut Node, *mut Node>,
    value2_matcher: *const Matcher<*mut Node, *mut Node>,
    value3_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let mut value_matchers = vector_Matcher_Node_ptr::new();
    let _value_matchers = rt::guard(&raw mut value_matchers);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value0_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value1_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value2_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value3_matcher);
    let p_1 = rt::operator_new(size_of::<IsTailCallMatcher>()) as *mut IsTailCallMatcher;
    IsTailCallMatcher::ctor(p_1, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn compiler_IsTailCall_Matcher_const_CallDescriptor_ptr_ref_Matcher_No_4d2a7(
    ret: *mut Matcher<*mut Node, *mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor, *const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node, *mut Node>,
    value1_matcher: *const Matcher<*mut Node, *mut Node>,
    value2_matcher: *const Matcher<*mut Node, *mut Node>,
    value3_matcher: *const Matcher<*mut Node, *mut Node>,
    value4_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let mut value_matchers = vector_Matcher_Node_ptr::new();
    let _value_matchers = rt::guard(&raw mut value_matchers);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value0_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value1_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value2_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value3_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value4_matcher);
    let p_1 = rt::operator_new(size_of::<IsTailCallMatcher>()) as *mut IsTailCallMatcher;
    IsTailCallMatcher::ctor(p_1, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn compiler_IsTailCall_Matcher_const_CallDescriptor_ptr_ref_Matcher_No_f1622(
    ret: *mut Matcher<*mut Node, *mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor, *const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node, *mut Node>,
    value1_matcher: *const Matcher<*mut Node, *mut Node>,
    value2_matcher: *const Matcher<*mut Node, *mut Node>,
    value3_matcher: *const Matcher<*mut Node, *mut Node>,
    value4_matcher: *const Matcher<*mut Node, *mut Node>,
    value5_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let mut value_matchers = vector_Matcher_Node_ptr::new();
    let _value_matchers = rt::guard(&raw mut value_matchers);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value0_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value1_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value2_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value3_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value4_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value5_matcher);
    let p_1 = rt::operator_new(size_of::<IsTailCallMatcher>()) as *mut IsTailCallMatcher;
    IsTailCallMatcher::ctor(p_1, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn compiler_IsTailCall_Matcher_const_CallDescriptor_ptr_ref_Matcher_No_9b176(
    ret: *mut Matcher<*mut Node, *mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor, *const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node, *mut Node>,
    value1_matcher: *const Matcher<*mut Node, *mut Node>,
    value2_matcher: *const Matcher<*mut Node, *mut Node>,
    value3_matcher: *const Matcher<*mut Node, *mut Node>,
    value4_matcher: *const Matcher<*mut Node, *mut Node>,
    value5_matcher: *const Matcher<*mut Node, *mut Node>,
    value6_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let mut value_matchers = vector_Matcher_Node_ptr::new();
    let _value_matchers = rt::guard(&raw mut value_matchers);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value0_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value1_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value2_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value3_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value4_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value5_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value6_matcher);
    let p_1 = rt::operator_new(size_of::<IsTailCallMatcher>()) as *mut IsTailCallMatcher;
    IsTailCallMatcher::ctor(p_1, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn compiler_IsTailCall_Matcher_const_CallDescriptor_ptr_ref_Matcher_No_bf18d(
    ret: *mut Matcher<*mut Node, *mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor, *const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node, *mut Node>,
    value1_matcher: *const Matcher<*mut Node, *mut Node>,
    value2_matcher: *const Matcher<*mut Node, *mut Node>,
    value3_matcher: *const Matcher<*mut Node, *mut Node>,
    value4_matcher: *const Matcher<*mut Node, *mut Node>,
    value5_matcher: *const Matcher<*mut Node, *mut Node>,
    value6_matcher: *const Matcher<*mut Node, *mut Node>,
    value7_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let mut value_matchers = vector_Matcher_Node_ptr::new();
    let _value_matchers = rt::guard(&raw mut value_matchers);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value0_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value1_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value2_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value3_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value4_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value5_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value6_matcher);
    vector_Matcher_Node_ptr::__Cr_push_back_Matcher_Node_ptr_ref_4b60f(&raw mut value_matchers, value7_matcher);
    let p_1 = rt::operator_new(size_of::<IsTailCallMatcher>()) as *mut IsTailCallMatcher;
    IsTailCallMatcher::ctor(p_1, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsSpeculativeAdditiveSafeIntegerAdd(
    ret: *mut Matcher<*mut Node, *mut Node>,
    hint_matcher: *const Matcher_NumberOperationHint,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::ctor(
        p_1,
        IrOpcode::kSpeculativeAdditiveSafeIntegerAdd,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsSpeculativeAdditiveSafeIntegerSubtract(
    ret: *mut Matcher<*mut Node, *mut Node>,
    hint_matcher: *const Matcher_NumberOperationHint,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::ctor(
        p_1,
        IrOpcode::kSpeculativeAdditiveSafeIntegerSubtract,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsSpeculativeNumberAdd(
    ret: *mut Matcher<*mut Node, *mut Node>,
    hint_matcher: *const Matcher_NumberOperationHint,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::ctor(
        p_1,
        IrOpcode::kSpeculativeNumberAdd,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsSpeculativeNumberBitwiseAnd(
    ret: *mut Matcher<*mut Node, *mut Node>,
    hint_matcher: *const Matcher_NumberOperationHint,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::ctor(
        p_1,
        IrOpcode::kSpeculativeNumberBitwiseAnd,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsSpeculativeNumberBitwiseOr(
    ret: *mut Matcher<*mut Node, *mut Node>,
    hint_matcher: *const Matcher_NumberOperationHint,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::ctor(
        p_1,
        IrOpcode::kSpeculativeNumberBitwiseOr,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsSpeculativeNumberBitwiseXor(
    ret: *mut Matcher<*mut Node, *mut Node>,
    hint_matcher: *const Matcher_NumberOperationHint,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::ctor(
        p_1,
        IrOpcode::kSpeculativeNumberBitwiseXor,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsSpeculativeNumberDivide(
    ret: *mut Matcher<*mut Node, *mut Node>,
    hint_matcher: *const Matcher_NumberOperationHint,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::ctor(
        p_1,
        IrOpcode::kSpeculativeNumberDivide,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsSpeculativeNumberModulus(
    ret: *mut Matcher<*mut Node, *mut Node>,
    hint_matcher: *const Matcher_NumberOperationHint,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::ctor(
        p_1,
        IrOpcode::kSpeculativeNumberModulus,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsSpeculativeNumberMultiply(
    ret: *mut Matcher<*mut Node, *mut Node>,
    hint_matcher: *const Matcher_NumberOperationHint,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::ctor(
        p_1,
        IrOpcode::kSpeculativeNumberMultiply,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsSpeculativeNumberPow(
    ret: *mut Matcher<*mut Node, *mut Node>,
    hint_matcher: *const Matcher_NumberOperationHint,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::ctor(
        p_1,
        IrOpcode::kSpeculativeNumberPow,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsSpeculativeNumberShiftLeft(
    ret: *mut Matcher<*mut Node, *mut Node>,
    hint_matcher: *const Matcher_NumberOperationHint,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::ctor(
        p_1,
        IrOpcode::kSpeculativeNumberShiftLeft,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsSpeculativeNumberShiftRight(
    ret: *mut Matcher<*mut Node, *mut Node>,
    hint_matcher: *const Matcher_NumberOperationHint,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::ctor(
        p_1,
        IrOpcode::kSpeculativeNumberShiftRight,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsSpeculativeNumberShiftRightLogical(
    ret: *mut Matcher<*mut Node, *mut Node>,
    hint_matcher: *const Matcher_NumberOperationHint,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::ctor(
        p_1,
        IrOpcode::kSpeculativeNumberShiftRightLogical,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsSpeculativeNumberSubtract(
    ret: *mut Matcher<*mut Node, *mut Node>,
    hint_matcher: *const Matcher_NumberOperationHint,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::ctor(
        p_1,
        IrOpcode::kSpeculativeNumberSubtract,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsSpeculativeSmallIntegerAdd(
    ret: *mut Matcher<*mut Node, *mut Node>,
    hint_matcher: *const Matcher_NumberOperationHint,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::ctor(
        p_1,
        IrOpcode::kSpeculativeSmallIntegerAdd,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsSpeculativeSmallIntegerSubtract(
    ret: *mut Matcher<*mut Node, *mut Node>,
    hint_matcher: *const Matcher_NumberOperationHint,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::ctor(
        p_1,
        IrOpcode::kSpeculativeSmallIntegerSubtract,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsSpeculativeNumberEqual(
    ret: *mut Matcher<*mut Node, *mut Node>,
    hint_matcher: *const Matcher_NumberOperationHint,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::ctor(
        p_1,
        IrOpcode::kSpeculativeNumberEqual,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsSpeculativeNumberLessThan(
    ret: *mut Matcher<*mut Node, *mut Node>,
    hint_matcher: *const Matcher_NumberOperationHint,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::ctor(
        p_1,
        IrOpcode::kSpeculativeNumberLessThan,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsSpeculativeNumberLessThanOrEqual(
    ret: *mut Matcher<*mut Node, *mut Node>,
    hint_matcher: *const Matcher_NumberOperationHint,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::ctor(
        p_1,
        IrOpcode::kSpeculativeNumberLessThanOrEqual,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsStringConcat(
    ret: *mut Matcher<*mut Node, *mut Node>,
    length_matcher: *const Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsStringConcatMatcher>()) as *mut IsStringConcatMatcher,
            IsStringConcatMatcher::new(length_matcher, lhs_matcher, rhs_matcher),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsAllocate(
    ret: *mut Matcher<*mut Node, *mut Node>,
    size_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsAllocateMatcher>()) as *mut IsAllocateMatcher,
            IsAllocateMatcher::new(size_matcher, effect_matcher, control_matcher),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsLoadField(
    ret: *mut Matcher<*mut Node, *mut Node>,
    access_matcher: *const Matcher<FieldAccess, FieldAccess>,
    base_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsLoadFieldMatcher>()) as *mut IsLoadFieldMatcher,
            IsLoadFieldMatcher::new(access_matcher, base_matcher, effect_matcher, control_matcher),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsStoreField(
    ret: *mut Matcher<*mut Node, *mut Node>,
    access_matcher: *const Matcher<FieldAccess, FieldAccess>,
    base_matcher: *const Matcher<*mut Node, *mut Node>,
    value_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsStoreFieldMatcher>()) as *mut IsStoreFieldMatcher;
    IsStoreFieldMatcher::ctor(p_1, access_matcher, base_matcher, value_matcher, effect_matcher, control_matcher);
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsLoadElement(
    ret: *mut Matcher<*mut Node, *mut Node>,
    access_matcher: *const Matcher<ElementAccess, ElementAccess>,
    base_matcher: *const Matcher<*mut Node, *mut Node>,
    index_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsLoadElementMatcher>()) as *mut IsLoadElementMatcher;
    IsLoadElementMatcher::ctor(p_1, access_matcher, base_matcher, index_matcher, effect_matcher, control_matcher);
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsStoreElement(
    ret: *mut Matcher<*mut Node, *mut Node>,
    access_matcher: *const Matcher<ElementAccess, ElementAccess>,
    base_matcher: *const Matcher<*mut Node, *mut Node>,
    index_matcher: *const Matcher<*mut Node, *mut Node>,
    value_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsStoreElementMatcher>()) as *mut IsStoreElementMatcher;
    IsStoreElementMatcher::ctor(
        p_1,
        access_matcher,
        base_matcher,
        index_matcher,
        value_matcher,
        effect_matcher,
        control_matcher,
    );
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsLoad(
    ret: *mut Matcher<*mut Node, *mut Node>,
    rep_matcher: *const Matcher<MachineType, MachineType>,
    base_matcher: *const Matcher<*mut Node, *mut Node>,
    index_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsLoadMatcher>()) as *mut IsLoadMatcher;
    IsLoadMatcher::ctor(p_1, rep_matcher, base_matcher, index_matcher, effect_matcher, control_matcher);
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsUnalignedLoad(
    ret: *mut Matcher<*mut Node, *mut Node>,
    rep_matcher: *const Matcher<MachineType, MachineType>,
    base_matcher: *const Matcher<*mut Node, *mut Node>,
    index_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsUnalignedLoadMatcher>()) as *mut IsUnalignedLoadMatcher;
    IsUnalignedLoadMatcher::ctor(p_1, rep_matcher, base_matcher, index_matcher, effect_matcher, control_matcher);
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsLoadFromObject(
    ret: *mut Matcher<*mut Node, *mut Node>,
    rep_matcher: *const Matcher<MachineType, MachineType>,
    base_matcher: *const Matcher<*mut Node, *mut Node>,
    index_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsLoadFromObjectMatcher>()) as *mut IsLoadFromObjectMatcher;
    IsLoadFromObjectMatcher::ctor(p_1, rep_matcher, base_matcher, index_matcher, effect_matcher, control_matcher);
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsLoadImmutable(
    ret: *mut Matcher<*mut Node, *mut Node>,
    rep_matcher: *const Matcher<MachineType, MachineType>,
    base_matcher: *const Matcher<*mut Node, *mut Node>,
    index_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsLoadImmutableMatcher>()) as *mut IsLoadImmutableMatcher,
            IsLoadImmutableMatcher::new(rep_matcher, base_matcher, index_matcher),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsStore(
    ret: *mut Matcher<*mut Node, *mut Node>,
    rep_matcher: *const Matcher<StoreRepresentation, StoreRepresentation>,
    base_matcher: *const Matcher<*mut Node, *mut Node>,
    index_matcher: *const Matcher<*mut Node, *mut Node>,
    value_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsStoreMatcher>()) as *mut IsStoreMatcher;
    IsStoreMatcher::ctor(p_1, rep_matcher, base_matcher, index_matcher, value_matcher, effect_matcher, control_matcher);
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsUnalignedStore(
    ret: *mut Matcher<*mut Node, *mut Node>,
    rep_matcher: *const Matcher<MachineRepresentation, MachineRepresentation>,
    base_matcher: *const Matcher<*mut Node, *mut Node>,
    index_matcher: *const Matcher<*mut Node, *mut Node>,
    value_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsUnalignedStoreMatcher>()) as *mut IsUnalignedStoreMatcher;
    IsUnalignedStoreMatcher::ctor(
        p_1,
        rep_matcher,
        base_matcher,
        index_matcher,
        value_matcher,
        effect_matcher,
        control_matcher,
    );
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsStoreToObject(
    ret: *mut Matcher<*mut Node, *mut Node>,
    rep_matcher: *const Matcher<ObjectAccess, ObjectAccess>,
    base_matcher: *const Matcher<*mut Node, *mut Node>,
    index_matcher: *const Matcher<*mut Node, *mut Node>,
    value_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    let p_1 = rt::operator_new(size_of::<IsStoreToObjectMatcher>()) as *mut IsStoreToObjectMatcher;
    IsStoreToObjectMatcher::ctor(
        p_1,
        rep_matcher,
        base_matcher,
        index_matcher,
        value_matcher,
        effect_matcher,
        control_matcher,
    );
    MakeMatcher_Node_ptr(ret, p_1 as *const MatcherInterface<*mut Node>);
}

pub unsafe fn IsStackSlot(
    ret: *mut Matcher<*mut Node, *mut Node>,
    rep_matcher: *const Matcher<StackSlotRepresentation, StackSlotRepresentation>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsStackSlotMatcher>()) as *mut IsStackSlotMatcher,
            IsStackSlotMatcher::new(rep_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsToNumber(
    ret: *mut Matcher<*mut Node, *mut Node>,
    base_matcher: *const Matcher<*mut Node, *mut Node>,
    context_matcher: *const Matcher<*mut Node, *mut Node>,
    effect_matcher: *const Matcher<*mut Node, *mut Node>,
    control_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsToNumberMatcher>()) as *mut IsToNumberMatcher,
            IsToNumberMatcher::new(base_matcher, context_matcher, effect_matcher, control_matcher),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsLoadContextNoCell(
    ret: *mut Matcher<*mut Node, *mut Node>,
    access_matcher: *const Matcher<ContextAccess, ContextAccess>,
    context_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsLoadContextNoCellMatcher>()) as *mut IsLoadContextNoCellMatcher,
            IsLoadContextNoCellMatcher::new(access_matcher, context_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsParameter(ret: *mut Matcher<*mut Node, *mut Node>, index_matcher: *mut Matcher_i32) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsParameterMatcher>()) as *mut IsParameterMatcher,
            IsParameterMatcher::new(index_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsLoadFramePointer(ret: *mut Matcher<*mut Node, *mut Node>) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<TestNodeMatcher>()) as *mut TestNodeMatcher,
            TestNodeMatcher::new(IrOpcode::kLoadFramePointer),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsLoadParentFramePointer(ret: *mut Matcher<*mut Node, *mut Node>) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<TestNodeMatcher>()) as *mut TestNodeMatcher,
            TestNodeMatcher::new(IrOpcode::kLoadParentFramePointer),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsInt32PairAdd(
    ret: *mut Matcher<*mut Node, *mut Node>,
    a_matcher: *const Matcher<*mut Node, *mut Node>,
    b_matcher: *const Matcher<*mut Node, *mut Node>,
    c_matcher: *const Matcher<*mut Node, *mut Node>,
    d_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsQuadopMatcher>()) as *mut IsQuadopMatcher,
            IsQuadopMatcher::new(IrOpcode::kInt32PairAdd, a_matcher, b_matcher, c_matcher, d_matcher),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsInt32PairSub(
    ret: *mut Matcher<*mut Node, *mut Node>,
    a_matcher: *const Matcher<*mut Node, *mut Node>,
    b_matcher: *const Matcher<*mut Node, *mut Node>,
    c_matcher: *const Matcher<*mut Node, *mut Node>,
    d_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsQuadopMatcher>()) as *mut IsQuadopMatcher,
            IsQuadopMatcher::new(IrOpcode::kInt32PairSub, a_matcher, b_matcher, c_matcher, d_matcher),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsInt32PairMul(
    ret: *mut Matcher<*mut Node, *mut Node>,
    a_matcher: *const Matcher<*mut Node, *mut Node>,
    b_matcher: *const Matcher<*mut Node, *mut Node>,
    c_matcher: *const Matcher<*mut Node, *mut Node>,
    d_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsQuadopMatcher>()) as *mut IsQuadopMatcher,
            IsQuadopMatcher::new(IrOpcode::kInt32PairMul, a_matcher, b_matcher, c_matcher, d_matcher),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsWord32PairShl(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    mid_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsTernopMatcher>()) as *mut IsTernopMatcher,
            IsTernopMatcher::new(IrOpcode::kWord32PairShl, lhs_matcher, mid_matcher, rhs_matcher),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsWord32PairShr(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    mid_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsTernopMatcher>()) as *mut IsTernopMatcher,
            IsTernopMatcher::new(IrOpcode::kWord32PairShr, lhs_matcher, mid_matcher, rhs_matcher),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsWord32PairSar(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    mid_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsTernopMatcher>()) as *mut IsTernopMatcher,
            IsTernopMatcher::new(IrOpcode::kWord32PairSar, lhs_matcher, mid_matcher, rhs_matcher),
        ) as *const MatcherInterface<*mut Node>,
    );
}

pub unsafe fn IsNumberEqual(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kNumberEqual, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberLessThan(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kNumberLessThan, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberSubtract(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kNumberSubtract, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberMultiply(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kNumberMultiply, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberShiftLeft(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kNumberShiftLeft, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberShiftRight(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kNumberShiftRight, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberShiftRightLogical(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kNumberShiftRightLogical, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberImul(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kNumberImul, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberAtan2(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kNumberAtan2, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberMax(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kNumberMax, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberMin(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kNumberMin, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberPow(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kNumberPow, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsReferenceEqual(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kReferenceEqual, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsWord32And(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kWord32And, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsWord32Or(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kWord32Or, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsWord32Xor(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kWord32Xor, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsWord32Sar(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kWord32Sar, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsWord32Shl(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kWord32Shl, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsWord32Shr(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kWord32Shr, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsWord32Ror(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kWord32Ror, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsWord32Equal(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kWord32Equal, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsWord64And(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kWord64And, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsWord64Or(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kWord64Or, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsWord64Xor(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kWord64Xor, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsWord64Sar(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kWord64Sar, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsWord64Shl(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kWord64Shl, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsWord64Shr(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kWord64Shr, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsWord64Equal(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kWord64Equal, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsInt32AddWithOverflow(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kInt32AddWithOverflow, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsInt32SubWithOverflow(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kInt32SubWithOverflow, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsInt32Add(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kInt32Add, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsInt32Div(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kInt32Div, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsInt32Sub(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kInt32Sub, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsInt32Mul(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kInt32Mul, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsInt32MulHigh(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kInt32MulHigh, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsInt32LessThan(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kInt32LessThan, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsUint32LessThan(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kUint32LessThan, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsUint32LessThanOrEqual(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kUint32LessThanOrEqual, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsInt64Add(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kInt64Add, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsInt64Div(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kInt64Div, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsInt64Sub(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kInt64Sub, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsInt64Mul(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kInt64Mul, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsInt64MulHigh(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kInt64MulHigh, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsInt64LessThan(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kInt64LessThan, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsUint64LessThan(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kUint64LessThan, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsJSAdd(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kJSAdd, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsJSParseInt(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kJSParseInt, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsFloat32Equal(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kFloat32Equal, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsFloat32LessThan(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kFloat32LessThan, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsFloat32LessThanOrEqual(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kFloat32LessThanOrEqual, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsFloat64Max(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kFloat64Max, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsFloat64Min(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kFloat64Min, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsFloat64Add(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kFloat64Add, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsFloat64Sub(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kFloat64Sub, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsFloat64Mul(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kFloat64Mul, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsFloat64InsertLowWord32(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kFloat64InsertLowWord32, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsFloat64InsertHighWord32(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcode::kFloat64InsertHighWord32, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsBooleanNot(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kBooleanNot, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsBitcastWordToTagged(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kBitcastWordToTagged, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsTruncateFloat64ToWord32(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kTruncateFloat64ToWord32, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsChangeFloat64ToInt32(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kChangeFloat64ToInt32, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsChangeFloat64ToUint32(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kChangeFloat64ToUint32, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsChangeInt32ToFloat64(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kChangeInt32ToFloat64, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsChangeInt32ToInt64(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kChangeInt32ToInt64, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsChangeUint32ToFloat64(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kChangeUint32ToFloat64, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsChangeUint32ToUint64(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kChangeUint32ToUint64, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsTruncateFloat64ToFloat32(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kTruncateFloat64ToFloat32, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsTruncateInt64ToInt32(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kTruncateInt64ToInt32, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsFloat32Abs(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kFloat32Abs, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsFloat32Neg(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kFloat32Neg, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsFloat64Abs(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kFloat64Abs, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsFloat64Neg(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kFloat64Neg, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsFloat64Sqrt(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kFloat64Sqrt, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsFloat64RoundDown(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kFloat64RoundDown, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsFloat64RoundTruncate(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kFloat64RoundTruncate, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsFloat64RoundTiesAway(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kFloat64RoundTiesAway, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsFloat64ExtractLowWord32(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kFloat64ExtractLowWord32, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsFloat64ExtractHighWord32(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kFloat64ExtractHighWord32, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberAbs(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberAbs, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberAcos(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberAcos, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberAcosh(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberAcosh, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberAsin(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberAsin, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberAsinh(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberAsinh, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberAtan(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberAtan, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberAtanh(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberAtanh, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberCeil(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberCeil, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberClz32(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberClz32, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberCbrt(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberCbrt, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberCos(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberCos, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberCosh(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberCosh, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberExp(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberExp, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberExpm1(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberExpm1, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberFloor(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberFloor, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberFround(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberFround, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberLog(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberLog, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberLog1p(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberLog1p, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberLog10(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberLog10, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberLog2(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberLog2, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberRound(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberRound, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberSign(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberSign, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberSin(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberSin, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberSinh(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberSinh, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberSqrt(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberSqrt, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberTan(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberTan, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberTanh(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberTanh, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberTrunc(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberTrunc, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberToBoolean(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberToBoolean, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberToInt32(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberToInt32, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberToUint32(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberToUint32, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsPlainPrimitiveToNumber(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kPlainPrimitiveToNumber, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsObjectIsFiniteNumber(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kObjectIsFiniteNumber, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberIsFinite(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberIsFinite, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsObjectIsInteger(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kObjectIsInteger, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsObjectIsSafeInteger(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kObjectIsSafeInteger, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsObjectIsNaN(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kObjectIsNaN, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsNumberIsNaN(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kNumberIsNaN, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsObjectIsReceiver(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kObjectIsReceiver, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsObjectIsSmi(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kObjectIsSmi, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsObjectIsUndetectable(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kObjectIsUndetectable, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsStringFromSingleCharCode(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kStringFromSingleCharCode, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsStringLength(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kStringLength, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsWord32Clz(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kWord32Clz, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsWord32Ctz(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kWord32Ctz, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsWord32Popcnt(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kWord32Popcnt, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsWord32ReverseBytes(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kWord32ReverseBytes, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsSpeculativeToNumber(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kSpeculativeToNumber, input_matcher),
        ))
        .base
        .base,
    );
}

/// Special-case Bitcast operators which are disabled when ENABLE_VERIFY_CSA is
/// not enabled.
pub unsafe fn IsBitcastTaggedToWord(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kBitcastTaggedToWord, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn IsBitcastWordToTaggedSigned(
    ret: *mut Matcher<*mut Node, *mut Node>,
    input_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    MakeMatcher_Node_ptr(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcode::kBitcastWordToTaggedSigned, input_matcher),
        ))
        .base
        .base,
    );
}

/// Helpers
#[inline]
pub unsafe fn IsIntPtrConstant(ret: *mut Matcher<*mut Node, *mut Node>, value: isize) {
    {
        rt::temp!(t_1, Matcher<isize, isize>);
        rt::temp!(t_2, Matcher_i32);
        if kSystemPointerSize == 8 {
            Matcher::<isize, isize>::ctor_isize(t_1.p(), value);
            IsInt64Constant(ret, t_1.live());
        } else {
            Matcher_i32::ctor(t_2.p(), value as i32);
            IsInt32Constant(ret, t_2.live());
        }
    }
}

#[inline]
pub unsafe fn IsIntPtrAdd(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    if kSystemPointerSize == 8 {
        IsInt64Add(ret, lhs_matcher, rhs_matcher);
    } else {
        IsInt32Add(ret, lhs_matcher, rhs_matcher);
    }
}

#[inline]
pub unsafe fn IsWordShl(
    ret: *mut Matcher<*mut Node, *mut Node>,
    lhs_matcher: *const Matcher<*mut Node, *mut Node>,
    rhs_matcher: *const Matcher<*mut Node, *mut Node>,
) {
    if kSystemPointerSize == 8 {
        IsWord64Shl(ret, lhs_matcher, rhs_matcher);
    } else {
        IsWord32Shl(ret, lhs_matcher, rhs_matcher);
    }
}

#[inline]
pub unsafe fn IsChangeInt32ToIntPtr(
    ret: *mut Matcher<*mut Node, *mut Node>,
    matcher: *const Matcher<*mut Node, *mut Node>,
) {
    if kSystemPointerSize == 8 {
        IsChangeInt32ToInt64(ret, matcher);
    } else {
        *ret = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(matcher);
    }
}

#[inline]
pub unsafe fn IsChangeUint32ToWord(
    ret: *mut Matcher<*mut Node, *mut Node>,
    matcher: *const Matcher<*mut Node, *mut Node>,
) {
    if kSystemPointerSize == 8 {
        IsChangeUint32ToUint64(ret, matcher);
    } else {
        *ret = Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(matcher);
    }
}
