// Preloaded into DbGate's npm build (node --require): its server listens on every address
// (server.listen(port)), so every TCP listen here is pinned to 127.0.0.1. Paths (unix sockets) pass through.
const net = require('net');
const listen = net.Server.prototype.listen;
net.Server.prototype.listen = function (...args) {
  const first = args[0];
  if (typeof first === 'number' || (typeof first === 'string' && /^\d+$/.test(first))) {
    const done = typeof args[args.length - 1] === 'function' ? args[args.length - 1] : undefined;
    return listen.call(this, Number(first), '127.0.0.1', done);
  }
  if (first && typeof first === 'object' && !first.path) {
    args[0] = { ...first, host: '127.0.0.1' };
  }
  return listen.apply(this, args);
};
