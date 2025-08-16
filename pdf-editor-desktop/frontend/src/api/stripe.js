// Minimal Stripe Checkout helper: open hosted checkout in a new window or iframe overlay
export function openStripeCheckout(sessionUrl){
  const w = window.open(sessionUrl, '_blank', 'noopener,noreferrer')
  return new Promise((resolve)=>{
    const iv = setInterval(()=>{
      if(w && w.closed){ clearInterval(iv); resolve(true) }
    }, 1000)
  })
}
