// SPDX-License-Identifier: GPL-2.0-only

#include <linux/capability.h>
#include <linux/cred.h>
#include <linux/errno.h>
#include <linux/kernel.h>
#include <linux/miscdevice.h>
#include <linux/module.h>
#include <linux/slab.h>
#include <linux/string.h>
#include <linux/uaccess.h>

#include "xierusu_internal.h"

struct xierusu_file_context {
	bool authenticated;
};

atomic_t xierusu_daemon_sessions = ATOMIC_INIT(0);

static bool xierusu_caller_privileged(void)
{
	return uid_eq(current_euid(), GLOBAL_ROOT_UID) && capable(CAP_SYS_ADMIN);
}

static bool xierusu_reserved_zero(const struct xierusu_request *request)
{
	unsigned int index;

	for (index = 0; index < ARRAY_SIZE(request->reserved); index++) {
		if (request->reserved[index] != 0)
			return false;
	}
	return true;
}

static int xierusu_validate_request(const struct xierusu_request *request)
{
	if (request->abi_version != XIERUSU_ABI_VERSION)
		return -EPROTO;
	if (request->struct_size != sizeof(*request))
		return -EMSGSIZE;
	if (request->nonce == 0)
		return -EINVAL;
	if (request->flags != 0 || !xierusu_reserved_zero(request))
		return -EINVAL;
	if (request->command < XIERUSU_CMD_GET_VERSION ||
	    request->command > XIERUSU_CMD_HANDSHAKE)
		return -EOPNOTSUPP;
	return 0;
}

static bool xierusu_command_uses_uid(u32 command)
{
	return command == XIERUSU_CMD_CHECK_UID ||
	       command == XIERUSU_CMD_GRANT_UID ||
	       command == XIERUSU_CMD_REVOKE_UID ||
	       command == XIERUSU_CMD_DENY_UID;
}

static void xierusu_fill_common_response(
	const struct xierusu_request *request,
	struct xierusu_response *response)
{
	response->abi_version = XIERUSU_ABI_VERSION;
	response->struct_size = sizeof(*response);
	response->nonce = request->nonce;
	strscpy((char *)response->version, XIERUSU_VERSION_STRING,
		sizeof(response->version));
}

static int xierusu_dispatch(
	struct xierusu_file_context *context,
	const struct xierusu_request *request,
	struct xierusu_response *response)
{
	struct xierusu_policy_stats stats;
	enum xierusu_policy policy;
	int ret;

	if (request->command == XIERUSU_CMD_HANDSHAKE) {
		if (!context->authenticated) {
			context->authenticated = true;
			atomic_inc(&xierusu_daemon_sessions);
		}
		response->status = XIERUSU_STATUS_ACTIVE;
		response->value = XIERUSU_ABI_VERSION;
		return 0;
	}
	if (!context->authenticated)
		return -EACCES;
	if (xierusu_command_uses_uid(request->command) &&
	    (request->uid < XIERUSU_UID_MIN || request->uid > XIERUSU_UID_MAX))
		return -ERANGE;

	switch (request->command) {
	case XIERUSU_CMD_GET_VERSION:
		response->status = XIERUSU_STATUS_ACTIVE;
		response->value = XIERUSU_ABI_VERSION;
		break;
	case XIERUSU_CMD_GET_STATUS:
		xierusu_policy_stats(&stats);
		response->status = XIERUSU_STATUS_ACTIVE;
		response->allow_count = stats.allow_count;
		response->deny_count = stats.deny_count;
		response->daemon_sessions = atomic_read(&xierusu_daemon_sessions);
		break;
	case XIERUSU_CMD_CHECK_UID:
		ret = xierusu_policy_get(request->uid, &policy);
		if (ret)
			return ret;
		response->value = policy;
		break;
	case XIERUSU_CMD_GRANT_UID:
		return xierusu_policy_set(request->uid, XIERUSU_POLICY_ALLOW);
	case XIERUSU_CMD_REVOKE_UID:
		return xierusu_policy_set(request->uid, XIERUSU_POLICY_ASK);
	case XIERUSU_CMD_DENY_UID:
		return xierusu_policy_set(request->uid, XIERUSU_POLICY_DENY);
	default:
		return -EOPNOTSUPP;
	}
	return 0;
}

static long xierusu_ioctl(struct file *file, unsigned int command,
			  unsigned long argument)
{
	struct xierusu_file_context *context = file->private_data;
	struct xierusu_exchange exchange;
	void __user *user_exchange = (void __user *)argument;
	int ret;

	if (command != XIERUSU_IOC_EXCHANGE)
		return -ENOTTY;
	if (!context || !xierusu_caller_privileged())
		return -EPERM;
	if (copy_from_user(&exchange, user_exchange, sizeof(exchange)))
		return -EFAULT;

	memset(&exchange.response, 0, sizeof(exchange.response));
	xierusu_fill_common_response(&exchange.request, &exchange.response);
	ret = xierusu_validate_request(&exchange.request);
	if (!ret)
		ret = xierusu_dispatch(context, &exchange.request,
				       &exchange.response);
	exchange.response.code = ret;

	if (copy_to_user(user_exchange, &exchange, sizeof(exchange)))
		return -EFAULT;
	return 0;
}

#ifdef CONFIG_COMPAT
static long xierusu_compat_ioctl(struct file *file, unsigned int command,
				 unsigned long argument)
{
	return xierusu_ioctl(file, command, argument);
}
#endif

static int xierusu_open(struct inode *inode, struct file *file)
{
	struct xierusu_file_context *context;
	int ret;

	if (!xierusu_caller_privileged())
		return -EPERM;
	ret = nonseekable_open(inode, file);
	if (ret)
		return ret;
	context = kzalloc(sizeof(*context), GFP_KERNEL);
	if (!context)
		return -ENOMEM;
	file->private_data = context;
	return 0;
}

static int xierusu_release(struct inode *inode, struct file *file)
{
	struct xierusu_file_context *context = file->private_data;

	(void)inode;
	if (context && context->authenticated)
		atomic_dec_if_positive(&xierusu_daemon_sessions);
	kfree(context);
	file->private_data = NULL;
	return 0;
}

static const struct file_operations xierusu_fops = {
	.owner = THIS_MODULE,
	.open = xierusu_open,
	.release = xierusu_release,
	.unlocked_ioctl = xierusu_ioctl,
#ifdef CONFIG_COMPAT
	.compat_ioctl = xierusu_compat_ioctl,
#endif
	.llseek = no_llseek,
};

static struct miscdevice xierusu_misc_device = {
	.minor = MISC_DYNAMIC_MINOR,
	.name = XIERUSU_DEVICE_NAME,
	.fops = &xierusu_fops,
	.mode = 0600,
};

int xierusu_device_init(void)
{
	return misc_register(&xierusu_misc_device);
}

void xierusu_device_exit(void)
{
	misc_deregister(&xierusu_misc_device);
}
