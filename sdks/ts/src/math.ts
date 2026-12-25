/**
 * HyperspaceDB Spatial and Cognitive Math SDK
 * Provides hyperbolic math functions and Cognitive AI metrics for solving LLM hallucinations.
 */

export function dot(a: number[], b: number[]): number {
    let sum = 0;
    for (let i = 0; i < a.length; i++) sum += a[i] * b[i];
    return sum;
}

export function normSq(v: number[]): number {
    return dot(v, v);
}

export function norm(v: number[]): number {
    return Math.sqrt(Math.max(normSq(v), 0.0));
}

function projectToBall(x: number[], c: number): number[] {
    const n = norm(x);
    const maxN = (1.0 / Math.sqrt(c)) - 1e-9;
    if (n <= maxN || n <= 1e-15) return [...x];
    const s = maxN / n;
    return x.map(v => v * s);
}

/** 1 for vectors inside the unit ball, otherwise a curvature so small that space is flat for them. */
export function fittingCurvature(vectors: number[][]): number {
    const largest = vectors.reduce((max, v) => Math.max(max, normSq(v)), 0);
    return largest < 1 - 1e-6 ? 1 : 1e-6 / largest;
}

export function mobiusAdd(x: number[], y: number[], c: number = 1.0): number[] {
    if (x.length !== y.length) throw new Error("Dimension mismatch");
    if (c <= 0.0) throw new Error("Curvature c must be > 0");
    const xy = dot(x, y);
    const x2 = normSq(x);
    const y2 = normSq(y);
    const numLeft = 1.0 + 2.0 * c * xy + c * y2;
    const numRight = 1.0 - c * x2;
    const den = 1.0 + 2.0 * c * xy + c * c * x2 * y2;
    if (Math.abs(den) < 1e-15) throw new Error("Möbius addition denominator too close to zero");
    return x.map((xi, i) => (numLeft * xi + numRight * y[i]) / den);
}

export function expMap(x: number[], v: number[], c: number = 1.0): number[] {
    if (x.length !== v.length) throw new Error("Dimension mismatch");
    if (c <= 0.0) throw new Error("Curvature c must be > 0");
    const x2 = normSq(x);
    const vNorm = Math.sqrt(Math.max(normSq(v), 0.0));
    if (vNorm < 1e-15) return [...x];
    const lambdaX = 2.0 / Math.max(1.0 - c * x2, 1e-15);
    const scale = Math.tanh(Math.sqrt(c) * lambdaX * vNorm / 2.0) / (Math.sqrt(c) * vNorm);
    const step = v.map(vi => scale * vi);
    return mobiusAdd(x, step, c);
}

export function logMap(x: number[], y: number[], c: number = 1.0): number[] {
    if (x.length !== y.length) throw new Error("Dimension mismatch");
    if (c <= 0.0) throw new Error("Curvature c must be > 0");
    const negX = x.map(xi => -xi);
    const delta = mobiusAdd(negX, y, c);
    const deltaNorm = Math.sqrt(Math.max(normSq(delta), 0.0));
    if (deltaNorm < 1e-15) return new Array(x.length).fill(0.0);
    const x2 = normSq(x);
    const lambdaX = 2.0 / Math.max(1.0 - c * x2, 1e-15);
    const factor = (2.0 / (lambdaX * Math.sqrt(c))) * Math.atanh(Math.min(Math.sqrt(c) * deltaNorm, 1.0 - 1e-15));
    return delta.map(di => factor * di / deltaNorm);
}

function gyro(u: number[], v: number[], w: number[], c: number = 1.0): number[] {
    const uv = mobiusAdd(u, v, c);
    const vw = mobiusAdd(v, w, c);
    const left = mobiusAdd(u, vw, c);
    const negUv = uv.map(z => -z);
    return mobiusAdd(negUv, left, c);
}

export function parallelTransport(x: number[], y: number[], v: number[], c: number = 1.0): number[] {
    if (x.length !== y.length || x.length !== v.length) throw new Error("Dimension mismatch");
    if (c <= 0.0) throw new Error("Curvature c must be > 0");
    const negX = x.map(xi => -xi);
    const gyr = gyro(y, negX, v, c);
    const lambdaX = 2.0 / Math.max(1.0 - c * normSq(x), 1e-15);
    const lambdaY = 2.0 / Math.max(1.0 - c * normSq(y), 1e-15);
    const scale = lambdaX / lambdaY;
    return gyr.map(gi => scale * gi);
}

export function frechetMean(points: number[][], c: number = 1.0, maxIter: number = 32, tol: number = 1e-6): number[] {
    if (points.length === 0) throw new Error("Points set cannot be empty");
    if (c <= 0.0) throw new Error("Curvature c must be > 0");
    const dim = points[0].length;
    let mu = projectToBall(points[0], c);
    for (let iter = 0; iter < Math.max(1, maxIter); iter++) {
        let grad = new Array(dim).fill(0.0);
        for (const p of points) {
            const lg = logMap(mu, p, c);
            for (let i = 0; i < dim; i++) grad[i] += lg[i];
        }
        const inv = 1.0 / points.length;
        for (let i = 0; i < dim; i++) grad[i] *= inv;
        const gNorm = norm(grad);
        if (gNorm <= Math.max(tol, 1e-15)) break;
        mu = expMap(mu, grad, c);
        mu = projectToBall(mu, c);
    }
    return mu;
}

// ==========================================
// Lorentz Model Math (Hyperboloid)
// ==========================================

/** Computes the Minkowski inner product (Lorentz product) between two vectors. */
export function lorentzProduct(u: number[], v: number[]): number {
    if (u.length === 0 || v.length === 0) return 0.0;
    let product = -u[0] * v[0];
    for (let i = 1; i < u.length; i++) product += u[i] * v[i];
    return product;
}

/** Computes the Lorentz distance between two points on the hyperboloid. */
export function lorentzDist(u: number[], v: number[]): number {
    const inner = -lorentzProduct(u, v);
    return Math.acosh(Math.max(inner, 1.0));
}

/** Converts a point from the Lorentz model (Hyperboloid) to the Poincaré Ball model (129 -> 128). */
export function lorentzToPoincare(x: number[]): number[] {
    if (x.length === 0) return [];
    const denom = Math.max(1.0 + x[0], 1e-12);
    const proj: number[] = [];
    for (let i = 1; i < x.length; i++) proj.push(x[i] / denom);
    return proj;
}

/** Converts a point from the Poincaré Ball model to the Lorentz model (128 -> 129). */
export function poincareToLorentz(p: number[]): number[] {
    const pSq = normSq(p);
    const denom = Math.max(1.0 - pSq, 1e-12);
    const x = [(1.0 + pSq) / denom];
    for (const pi of p) x.push((2.0 * pi) / denom);
    return x;
}

/** Ensures a vector satisfies the Lorentz constraint -x0^2 + |x|^2 = -1 (stabilization). */
export function projectToHyperboloid(v: number[]): number[] {
    if (v.length === 0) return [];
    const res = [...v];
    let spatialNormSq = 0;
    for (let i = 1; i < res.length; i++) spatialNormSq += res[i] * res[i];
    res[0] = Math.sqrt(1.0 + spatialNormSq);
    return res;
}

// ==========================================
// Cognitive Math SDK (Spatial AI Engine)
// ==========================================

/**
 * Calculates the spatial entropy (dispersion) of a `candidate` vector relative to its `neighbors`.
 * Used to track LLM hallucinations (Task 2.3.1).
 * Returns a value in [0, 1) where values approaching 1 imply high chaos (hallucination).
 */
export function localEntropy(candidate: number[], neighbors: number[][], c: number = 1.0): number {
    if (neighbors.length === 0) return 1.0;
    let totalDeviation = 0.0;
    for (const neighbor of neighbors) {
        const diff = logMap(candidate, neighbor, c);
        totalDeviation += norm(diff);
    }
    const meanDeviation = totalDeviation / neighbors.length;
    return 1.0 - Math.exp(-meanDeviation);
}

/** Computes hybrid distance (Lorentz H³² over 0..33 + Euclidean over 33..801). */
export function hybridDistance(u: number[], v: number[]): number {
    if (u.length >= 801 && v.length >= 801) {
        let mink = -u[0] * v[0];
        for (let i = 1; i < 33; i++) mink += u[i] * v[i];
        const lorDist = Math.acosh(Math.max(1.0, -mink));

        let eucSq = 0.0;
        for (let i = 33; i < u.length; i++) {
            const diff = u[i] - v[i];
            eucSq += diff * diff;
        }
        return lorDist + Math.sqrt(eucSq);
    } else {
        let sumSq = 0.0;
        for (let i = 0; i < u.length; i++) {
            const diff = u[i] - v[i];
            sumSq += diff * diff;
        }
        return Math.sqrt(sumSq);
    }
}

/**
 * Evaluates if a trajectory of vectors (e.g. Chain of Thought) converges toward a solution goal attractor.
 * Negative values indicate distance contraction (stable convergence), positive indicate goal divergence (hallucination).
 */
export function lyapunovConvergence(trajectory: number[][], c: number = 1.0): number {
    if (trajectory.length < 3) throw new Error("Need at least 3 points");
    const goal = trajectory[trajectory.length - 1];
    let lyapSum = 0.0;
    let count = 0;
    for (let i = 0; i < trajectory.length - 2; i++) {
        const d0 = hybridDistance(trajectory[i], goal);
        const d1 = hybridDistance(trajectory[i+1], goal);
        if (d0 > 1e-12) {
            lyapSum += (d1 - d0) / d0;
            count++;
        }
    }
    return count > 0 ? lyapSum / count : 0.0;
}

/**
 * Extrapolates the trajectory in linear space (Koopman linearization) by tracking the 
 * shift vector from `past` to `current` and projecting it forward.
 */
export function koopmanExtrapolate(past: number[], current: number[], steps: number, c: number = 1.0): number[] {
    const velocityAtPast = logMap(past, current, c);
    const velocityAtCurrent = parallelTransport(past, current, velocityAtPast, c);
    const futureVelocity = velocityAtCurrent.map(v => v * steps);
    return expMap(current, futureVelocity, c);
}

/**
 * Resonates a thought vector towards a global context vector (Phase-Locked Loop context synchronization).
 * Pulls the thought towards the context along the geodesic by `resonanceFactor` [0, 1].
 */
export function contextResonance(thought: number[], globalContext: number[], resonanceFactor: number, c: number = 1.0): number[] {
    const pullDir = logMap(thought, globalContext, c);
    const factor = Math.max(0.0, Math.min(1.0, resonanceFactor));
    const appliedPull = pullDir.map(v => v * factor);
    return expMap(thought, appliedPull, c);
}


export function generateOrthogonalMatrix(dimension: number, seedBytes: Uint8Array): number[][] {
    const crypto = require('crypto');
    const matrix: number[][] = [];
    let currentHash = crypto.createHash('sha256').update(seedBytes).digest();
    let hashOffset = 0;
    
    for (let i = 0; i < dimension; i++) {
        const row: number[] = [];
        for (let j = 0; j < dimension; j++) {
            if (hashOffset >= 32) {
                currentHash = crypto.createHash('sha256').update(currentHash).digest();
                hashOffset = 0;
            }
            const val = (currentHash.readUInt32LE(hashOffset) / 4294967296.0) * 2.0 - 1.0;
            row.push(val);
            hashOffset += 4;
        }
        matrix.push(row);
    }
    
    // Gram-Schmidt Orthonormalization with Reorthogonalization (twice is enough)
    for (let i = 0; i < dimension; i++) {
        let v = matrix[i];
        for (let j = 0; j < i; j++) {
            const u = matrix[j];
            let uDotV = dot(u, v);
            v = v.map((vi, k) => vi - uDotV * u[k]);
            
            // Re-project to eliminate floating-point leakage
            uDotV = dot(u, v);
            v = v.map((vi, k) => vi - uDotV * u[k]);
        }
        const vNorm = norm(v);
        if (vNorm > 1e-15) {
            matrix[i] = v.map(vi => vi / vNorm);
        } else {
            matrix[i] = new Array(dimension).fill(0);
            matrix[i][i] = 1.0;
        }
    }
    
    return matrix;
}

export function generateLorentzMatrix(dimension: number, seedBytes: Uint8Array): number[][] {
    const d = dimension - 1;
    const crypto = require('crypto');
    const rSeed = crypto.createHash('sha256').update(seedBytes).update("spatial").digest();
    const R = generateOrthogonalMatrix(d, rSeed);
    
    const bSeed = crypto.createHash('sha256').update(seedBytes).update("boost").digest();
    let beta: number[] = [];
    let currentHash = bSeed;
    let hashOffset = 0;
    for (let i = 0; i < d; i++) {
        if (hashOffset >= 32) {
            currentHash = crypto.createHash('sha256').update(currentHash).digest();
            hashOffset = 0;
        }
        const val = (currentHash.readUInt32LE(hashOffset) / 4294967296.0) * 2.0 - 1.0;
        beta.push(val);
        hashOffset += 4;
    }
    
    const betaNorm = norm(beta);
    if (betaNorm > 1e-15) {
        beta = beta.map(v => (v / betaNorm) * 0.1);
    } else {
        beta = new Array(d).fill(0);
        beta[0] = 0.1;
    }
    
    const betaSq = dot(beta, beta);
    const gamma = 1.0 / Math.sqrt(1.0 - betaSq);
    
    const Lambda_B: number[][] = [];
    for (let i = 0; i < dimension; i++) {
        Lambda_B.push(new Array(dimension).fill(0));
    }
    
    Lambda_B[0][0] = gamma;
    for (let j = 1; j < dimension; j++) {
        Lambda_B[0][j] = -gamma * beta[j - 1];
        Lambda_B[j][0] = -gamma * beta[j - 1];
    }
    
    const factor = (gamma - 1.0) / betaSq;
    for (let i = 1; i < dimension; i++) {
        for (let j = 1; j < dimension; j++) {
            const delta = i === j ? 1.0 : 0.0;
            Lambda_B[i][j] = delta + factor * beta[i - 1] * beta[j - 1];
        }
    }
    
    const Lambda_R: number[][] = [];
    for (let i = 0; i < dimension; i++) {
        Lambda_R.push(new Array(dimension).fill(0));
    }
    Lambda_R[0][0] = 1.0;
    for (let i = 1; i < dimension; i++) {
        for (let j = 1; j < dimension; j++) {
            Lambda_R[i][j] = R[i - 1][j - 1];
        }
    }
    
    const Lambda: number[][] = [];
    for (let i = 0; i < dimension; i++) {
        const row: number[] = [];
        for (let j = 0; j < dimension; j++) {
            let sum = 0;
            for (let k = 0; k < dimension; k++) {
                sum += Lambda_R[i][k] * Lambda_B[k][j];
            }
            row.push(sum);
        }
        Lambda.push(row);
    }
    
    return Lambda;
}

export function projectVector(v: number[], projectionMatrix: number[][]): number[] {
    const dimension = v.length;
    const projected: number[] = new Array(dimension).fill(0);
    for (let j = 0; j < dimension; j++) {
        let sum = 0;
        for (let i = 0; i < dimension; i++) {
            sum += v[i] * projectionMatrix[i][j];
        }
        projected[j] = sum;
    }
    return projected;
}

export function injectAnisotropicNoise(vector: number[], noiseSeed: Uint8Array, sigma: number = 0.02): number[] {
    if (sigma <= 0.0) return [...vector];
    
    const crypto = require('crypto');
    const vecBytes = Buffer.from(vector.toString());
    const hash = crypto.createHash('sha256').update(noiseSeed).update(vecBytes).digest();
    
    let currentHash = hash;
    const noise: number[] = [];
    for (let i = 0; i < vector.length; i++) {
        if (currentHash.length < 16) {
            currentHash = crypto.createHash('sha256').update(currentHash).digest();
        }
        
        const u1 = Math.max(1e-15, (currentHash.readUInt32LE(0) + 1) / 4294967296);
        const u2 = Math.max(1e-15, (currentHash.readUInt32LE(4) + 1) / 4294967296);
        
        const z0 = Math.sqrt(-2.0 * Math.log(u1)) * Math.cos(2.0 * Math.PI * u2);
        noise.push(z0 * sigma);
        
        currentHash = currentHash.subarray(8);
    }
    
    const noisy = vector.map((v, i) => v + noise[i]);
    const origNorm = norm(vector);
    const noisyNorm = norm(noisy);
    if (noisyNorm > 1e-15) {
        return noisy.map(v => (v / noisyNorm) * origNorm);
    }
    return noisy;
}

