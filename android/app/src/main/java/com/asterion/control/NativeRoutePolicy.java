package com.asterion.control;

/** Admission policy for alternative paths to the SAME pinned Control endpoint.
 * Does not request networks, override VPN, change settings, or admit new endpoints.
 */
final class NativeRoutePolicy {
  private NativeRoutePolicy(){}
  static boolean alternativeAllowed(boolean defaultPhysical,boolean anyVpn,
      boolean vpnPolicyPermits,boolean candidateValidated,boolean candidatePhysical){
    return defaultPhysical&&!anyVpn&&vpnPolicyPermits&&candidateValidated&&candidatePhysical;
  }
  static boolean retryAlternate(String stage,boolean sessionWasEstablished){
    return !sessionWasEstablished&&("dns".equals(stage)||"tcp".equals(stage));
  }
}
