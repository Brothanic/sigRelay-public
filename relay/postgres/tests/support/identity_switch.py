"""C8-ASTRA-R3-01 test-only driver: run the unchanged `cluster.recover_empty` for cluster A while its endpoint
switches to another live cluster right after the n-th identity verification (1: at entry; 2: after R4's restart).

argv: <relay/postgres dir> <A folder> <other socket> <other port> <n>. Prints one fixed result line."""
import sys

sys.path.insert(0, sys.argv[1])
import cluster  # noqa: E402

folder, socket, port, switch_after = sys.argv[2], sys.argv[3], int(sys.argv[4]), int(sys.argv[5])
info = cluster.cluster_info(folder)
verified = cluster._identity
seen = [0]


def identity(i):
    served = verified(i)
    seen[0] += 1
    if seen[0] == switch_after:
        i['socket'], i['port'] = socket, port
    return served


cluster._identity = identity
try:
    cluster.recover_empty(info)
    print('C8SWITCH recovered')
except cluster.RecoveryRefusal as refusal:
    print('C8SWITCH ' + str(refusal))
print('C8SWITCH verifications %d' % seen[0])
