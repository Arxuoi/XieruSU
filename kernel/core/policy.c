// SPDX-License-Identifier: GPL-2.0-only

#include <linux/errno.h>
#include <linux/mutex.h>
#include <linux/slab.h>
#include <linux/user_namespace.h>
#include <linux/xarray.h>

#include "xierusu_internal.h"

static DEFINE_XARRAY(xierusu_policies);
static DEFINE_MUTEX(xierusu_policy_lock);
static u32 xierusu_allow_count;
static u32 xierusu_deny_count;

static bool xierusu_uid_valid(u32 uid)
{
	kuid_t kuid;

	if (uid < XIERUSU_UID_MIN || uid > XIERUSU_UID_MAX)
		return false;
	kuid = make_kuid(&init_user_ns, uid);
	return uid_valid(kuid);
}

static void xierusu_remove_from_count(enum xierusu_policy policy)
{
	if (policy == XIERUSU_POLICY_ALLOW && xierusu_allow_count > 0)
		xierusu_allow_count--;
	else if (policy == XIERUSU_POLICY_DENY && xierusu_deny_count > 0)
		xierusu_deny_count--;
}

static void xierusu_add_to_count(enum xierusu_policy policy)
{
	if (policy == XIERUSU_POLICY_ALLOW)
		xierusu_allow_count++;
	else if (policy == XIERUSU_POLICY_DENY)
		xierusu_deny_count++;
}

int xierusu_policy_init(void)
{
	xa_init(&xierusu_policies);
	xierusu_allow_count = 0;
	xierusu_deny_count = 0;
	return 0;
}

void xierusu_policy_exit(void)
{
	mutex_lock(&xierusu_policy_lock);
	xa_destroy(&xierusu_policies);
	xierusu_allow_count = 0;
	xierusu_deny_count = 0;
	mutex_unlock(&xierusu_policy_lock);
}

int xierusu_policy_get(u32 uid, enum xierusu_policy *policy)
{
	void *entry;

	if (!policy)
		return -EINVAL;
	if (!xierusu_uid_valid(uid))
		return -ERANGE;

	mutex_lock(&xierusu_policy_lock);
	entry = xa_load(&xierusu_policies, uid);
	*policy = entry ? xa_to_value(entry) : XIERUSU_POLICY_ASK;
	mutex_unlock(&xierusu_policy_lock);
	return 0;
}

int xierusu_policy_set(u32 uid, enum xierusu_policy policy)
{
	void *entry;
	void *old_entry;
	enum xierusu_policy old_policy;
	int ret = 0;

	if (!xierusu_uid_valid(uid))
		return -ERANGE;
	if (policy < XIERUSU_POLICY_ASK || policy > XIERUSU_POLICY_DENY)
		return -EINVAL;

	mutex_lock(&xierusu_policy_lock);
	old_entry = xa_load(&xierusu_policies, uid);
	old_policy = old_entry ? xa_to_value(old_entry) : XIERUSU_POLICY_ASK;
	if (old_policy == policy)
		goto out;

	if (policy == XIERUSU_POLICY_ASK) {
		xa_erase(&xierusu_policies, uid);
	} else {
		entry = xa_store(&xierusu_policies, uid, xa_mk_value(policy),
				 GFP_KERNEL);
		if (xa_is_err(entry)) {
			ret = xa_err(entry);
			goto out;
		}
	}

	xierusu_remove_from_count(old_policy);
	xierusu_add_to_count(policy);
	xierusu_debug("policy uid=%u old=%u new=%u\n", uid, old_policy,
		       policy);
out:
	mutex_unlock(&xierusu_policy_lock);
	return ret;
}

void xierusu_policy_stats(struct xierusu_policy_stats *stats)
{
	if (!stats)
		return;
	mutex_lock(&xierusu_policy_lock);
	stats->allow_count = xierusu_allow_count;
	stats->deny_count = xierusu_deny_count;
	mutex_unlock(&xierusu_policy_lock);
}

