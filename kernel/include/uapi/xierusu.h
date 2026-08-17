/* SPDX-License-Identifier: GPL-2.0-only WITH Linux-syscall-note */
#ifndef _UAPI_XIERUSU_H
#define _UAPI_XIERUSU_H

#include <linux/ioctl.h>
#include <linux/types.h>

#define XIERUSU_ABI_VERSION 1U
#define XIERUSU_VERSION_STRING "0.1.0-dev"
#define XIERUSU_DEVICE_NAME "xierusu"

#define XIERUSU_UID_MIN 1000U
#define XIERUSU_UID_MAX 999999U

enum xierusu_cmd {
	XIERUSU_CMD_UNSPEC = 0,
	XIERUSU_CMD_GET_VERSION = 1,
	XIERUSU_CMD_GET_STATUS = 2,
	XIERUSU_CMD_CHECK_UID = 3,
	XIERUSU_CMD_GRANT_UID = 4,
	XIERUSU_CMD_REVOKE_UID = 5,
	XIERUSU_CMD_DENY_UID = 6,
	XIERUSU_CMD_HANDSHAKE = 7,
};

enum xierusu_policy {
	XIERUSU_POLICY_ASK = 0,
	XIERUSU_POLICY_ALLOW = 1,
	XIERUSU_POLICY_DENY = 2,
};

enum xierusu_status {
	XIERUSU_STATUS_INACTIVE = 0,
	XIERUSU_STATUS_ACTIVE = 1,
};

struct xierusu_request {
	__u16 abi_version;
	__u16 struct_size;
	__u32 command;
	__u32 uid;
	__u32 flags;
	__u64 nonce;
	__u32 client_version;
	__u32 reserved[9];
};

struct xierusu_response {
	__u16 abi_version;
	__u16 struct_size;
	__s32 code;
	__u32 status;
	__u32 value;
	__u32 allow_count;
	__u32 deny_count;
	__u32 daemon_sessions;
	__u32 reserved0;
	__u64 nonce;
	__u8 version[24];
};

struct xierusu_exchange {
	struct xierusu_request request;
	struct xierusu_response response;
};

#define XIERUSU_IOC_MAGIC 0xE1
#define XIERUSU_IOC_EXCHANGE \
	_IOWR(XIERUSU_IOC_MAGIC, 0x01, struct xierusu_exchange)

#endif /* _UAPI_XIERUSU_H */

