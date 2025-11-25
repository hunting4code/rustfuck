#!/usr/bin/bash

cp target/release/rustfuck /usr/bin/
chmod 0755 /usr/bin/rustfuck
chown root:root /usr/bin/rustfuck