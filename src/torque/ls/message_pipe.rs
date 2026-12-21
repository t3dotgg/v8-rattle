// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/message-pipe.h

use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::ls::message_handler::write_message;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn write_message_plain(p0: *mut JsonValue) { write_message(Ptr::new(p0)) }
