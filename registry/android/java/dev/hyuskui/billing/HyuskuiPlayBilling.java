package dev.hyuskui.billing;

import android.app.Activity;
import android.content.Intent;
import android.net.Uri;
import android.os.Handler;
import android.os.Looper;

import com.android.billingclient.api.AcknowledgePurchaseParams;
import com.android.billingclient.api.BillingClient;
import com.android.billingclient.api.BillingClientStateListener;
import com.android.billingclient.api.BillingFlowParams;
import com.android.billingclient.api.BillingResult;
import com.android.billingclient.api.PendingPurchasesParams;
import com.android.billingclient.api.ProductDetails;
import com.android.billingclient.api.Purchase;
import com.android.billingclient.api.QueryProductDetailsParams;
import com.android.billingclient.api.QueryPurchasesParams;

import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.atomic.AtomicInteger;

/**
 * Google Play Billing for registry/android/play_billing.rs.
 *
 * Rust starts a request with one of the static methods, which returns a request id, then polls
 * {@link #take(int)} until the answer arrives. All Billing calls run on the UI thread, and no Java
 * thread ever calls into Rust, so answers reach GPUI on its own thread.
 *
 * Answers are lines: the first is a status ("ok", "purchased", "pending", "cancelled" or "error"),
 * then one line per record with tab-separated fields.
 */
public final class HyuskuiPlayBilling {
    private static final AtomicInteger NEXT_ID = new AtomicInteger(1);
    private static final Map<Integer, String> ANSWERS = new ConcurrentHashMap<>();
    private static final Map<String, ProductDetails> DETAILS = new HashMap<>();
    private static final List<Runnable> WAITING = new ArrayList<>();
    /** Lookups to run again if Play drops them while it's still connecting. */
    private static final Map<Integer, Retry> RETRIES = new ConcurrentHashMap<>();
    /** How many times, and how long apart, a dropped lookup runs again. */
    private static final int LOOKUP_RETRIES = 3;
    private static final long RETRY_DELAY_MS = 1000;

    private static BillingClient client;
    private static boolean connecting;
    /** The request waiting on onPurchasesUpdated; Play shows one purchase sheet at a time. */
    private static int purchaseRequest;

    private HyuskuiPlayBilling() {}

    /** The answer to request `id`, or null while it's still running. Each answer is taken once. */
    public static String take(int id) {
        return ANSWERS.remove(id);
    }

    /** Looks up products by id, as subscriptions and as one-time products. */
    public static int queryProducts(final Activity activity, final String newlineSeparatedIds) {
        final int id = NEXT_ID.getAndIncrement();
        final List<String> ids = new ArrayList<>();
        for (String s : newlineSeparatedIds.split("\n")) {
            if (!s.isEmpty()) ids.add(s);
        }
        lookup(activity, id, new Runnable() {
            @Override public void run() {
                query(id, ids, BillingClient.ProductType.SUBS, new ArrayList<ProductDetails>());
            }
        });
        return id;
    }

    /** Opens Play's purchase sheet for a product returned by queryProducts. */
    public static int purchase(final Activity activity, final String productId, final String offerToken) {
        final int id = NEXT_ID.getAndIncrement();
        whenReady(activity, id, new Runnable() {
            @Override public void run() {
                ProductDetails details = DETAILS.get(productId);
                if (details == null) {
                    answer(id, "error\n" + BillingClient.BillingResponseCode.ITEM_UNAVAILABLE
                        + "\tLoad the product before buying it.");
                    return;
                }
                if (purchaseRequest != 0) {
                    answer(id, "error\n" + BillingClient.BillingResponseCode.DEVELOPER_ERROR
                        + "\tA purchase is already open.");
                    return;
                }
                BillingFlowParams.ProductDetailsParams.Builder item =
                    BillingFlowParams.ProductDetailsParams.newBuilder().setProductDetails(details);
                if (offerToken != null && !offerToken.isEmpty()) item.setOfferToken(offerToken);
                BillingFlowParams params = BillingFlowParams.newBuilder()
                    .setProductDetailsParamsList(Collections.singletonList(item.build()))
                    .build();
                purchaseRequest = id;
                BillingResult result = client.launchBillingFlow(activity, params);
                if (result.getResponseCode() != BillingClient.BillingResponseCode.OK) {
                    purchaseRequest = 0;
                    answer(id, error(result));
                }
            }
        });
        return id;
    }

    /** Everything the buyer owns now: active subscriptions, then one-time products. */
    public static int restore(final Activity activity) {
        final int id = NEXT_ID.getAndIncrement();
        lookup(activity, id, new Runnable() {
            @Override public void run() {
                owned(id, BillingClient.ProductType.SUBS, new StringBuilder("ok\n"));
            }
        });
        return id;
    }

    /** Opens Play's subscriptions page, for managing and canceling. */
    public static void manage(final Activity activity, final String productId) {
        String url = "https://play.google.com/store/account/subscriptions?package="
            + activity.getPackageName();
        if (productId != null && !productId.isEmpty()) url += "&sku=" + Uri.encode(productId);
        Intent intent = new Intent(Intent.ACTION_VIEW, Uri.parse(url));
        intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        activity.startActivity(intent);
    }

    // Connection

    /**
     * Runs a lookup that is safe to repeat once Play is connected. Just after launch Play can
     * answer the first requests with SERVICE_UNAVAILABLE ("Timeout communicating with service")
     * or SERVICE_DISCONNECTED and connect a moment later, so those two run again before failing.
     * Purchases never go through here: running one twice could open two purchase sheets.
     */
    private static void lookup(final Activity activity, final int id, final Runnable work) {
        RETRIES.put(id, new Retry(activity, work, LOOKUP_RETRIES));
        whenReady(activity, id, work);
    }

    /** A lookup to run again, and how many more times it may. */
    private static final class Retry {
        final Activity activity;
        final Runnable work;
        int left;

        Retry(Activity activity, Runnable work, int left) {
            this.activity = activity;
            this.work = work;
            this.left = left;
        }
    }

    /** Whether `text` is an error Play gives while it's still connecting. */
    private static boolean whileConnecting(String text) {
        if (!text.startsWith("error\n")) return false;
        String rest = text.substring("error\n".length());
        int tab = rest.indexOf('\t');
        String code = tab < 0 ? rest.trim() : rest.substring(0, tab);
        return code.equals(String.valueOf(BillingClient.BillingResponseCode.SERVICE_UNAVAILABLE))
            || code.equals(String.valueOf(BillingClient.BillingResponseCode.SERVICE_DISCONNECTED));
    }

    private static void whenReady(final Activity activity, final int id, final Runnable work) {
        activity.runOnUiThread(new Runnable() {
            @Override public void run() {
                if (client == null) {
                    client = BillingClient.newBuilder(activity.getApplicationContext())
                        .setListener(HyuskuiPlayBilling::onPurchasesUpdated)
                        .enablePendingPurchases(
                            PendingPurchasesParams.newBuilder().enableOneTimeProducts().build())
                        .enableAutoServiceReconnection()
                        .build();
                }
                if (client.isReady()) {
                    work.run();
                    return;
                }
                WAITING.add(new Failable(id, work));
                if (connecting) return;
                connecting = true;
                client.startConnection(new BillingClientStateListener() {
                    @Override public void onBillingSetupFinished(BillingResult result) {
                        connecting = false;
                        List<Runnable> waiting = new ArrayList<>(WAITING);
                        WAITING.clear();
                        boolean ok = result.getResponseCode() == BillingClient.BillingResponseCode.OK;
                        for (Runnable r : waiting) {
                            if (ok) {
                                r.run();
                            } else {
                                answer(((Failable) r).id, error(result));
                            }
                        }
                    }

                    @Override public void onBillingServiceDisconnected() {
                        // enableAutoServiceReconnection reconnects on the next call. Anything still
                        // waiting fails now rather than waiting for a call that may never come.
                        connecting = false;
                        List<Runnable> waiting = new ArrayList<>(WAITING);
                        WAITING.clear();
                        for (Runnable r : waiting) {
                            answer(((Failable) r).id, "error\n"
                                + BillingClient.BillingResponseCode.SERVICE_DISCONNECTED
                                + "\tGoogle Play disconnected.\n");
                        }
                    }
                });
            }
        });
    }

    /** Work waiting for the connection, with the request to fail if it doesn't come up. */
    private static final class Failable implements Runnable {
        final int id;
        final Runnable work;

        Failable(int id, Runnable work) {
            this.id = id;
            this.work = work;
        }

        @Override public void run() {
            work.run();
        }
    }

    // Products

    private static void query(final int id, final List<String> ids, final String type,
                              final List<ProductDetails> found) {
        List<QueryProductDetailsParams.Product> products = new ArrayList<>();
        for (String productId : ids) {
            products.add(QueryProductDetailsParams.Product.newBuilder()
                .setProductId(productId)
                .setProductType(type)
                .build());
        }
        QueryProductDetailsParams params =
            QueryProductDetailsParams.newBuilder().setProductList(products).build();
        client.queryProductDetailsAsync(params, (result, details) -> {
            if (result.getResponseCode() != BillingClient.BillingResponseCode.OK) {
                answer(id, error(result));
                return;
            }
            found.addAll(details.getProductDetailsList());
            if (type.equals(BillingClient.ProductType.SUBS)) {
                List<String> rest = new ArrayList<>(ids);
                for (ProductDetails d : found) rest.remove(d.getProductId());
                if (!rest.isEmpty()) {
                    query(id, rest, BillingClient.ProductType.INAPP, found);
                    return;
                }
            }
            StringBuilder out = new StringBuilder("ok\n");
            for (ProductDetails d : found) {
                DETAILS.put(d.getProductId(), d);
                String line = describe(d);
                if (line != null) out.append(line).append('\n');
            }
            answer(id, out.toString());
        });
    }

    /** id, title, formatted price, micros, currency, ISO 8601 period, offer token. */
    private static String describe(ProductDetails d) {
        List<ProductDetails.SubscriptionOfferDetails> offers = d.getSubscriptionOfferDetails();
        if (offers != null) {
            // The base plan is the offer without an offer id; its last phase is the renewing price.
            ProductDetails.SubscriptionOfferDetails base = null;
            for (ProductDetails.SubscriptionOfferDetails o : offers) {
                if (o.getOfferId() == null) {
                    base = o;
                    break;
                }
            }
            if (base == null && !offers.isEmpty()) base = offers.get(0);
            if (base == null) return null;
            List<ProductDetails.PricingPhase> phases = base.getPricingPhases().getPricingPhaseList();
            if (phases.isEmpty()) return null;
            ProductDetails.PricingPhase p = phases.get(phases.size() - 1);
            return join(d.getProductId(), d.getName(), p.getFormattedPrice(),
                String.valueOf(p.getPriceAmountMicros()), p.getPriceCurrencyCode(),
                p.getBillingPeriod(), base.getOfferToken());
        }
        List<ProductDetails.OneTimePurchaseOfferDetails> once = d.getOneTimePurchaseOfferDetailsList();
        if (once == null || once.isEmpty()) return null;
        ProductDetails.OneTimePurchaseOfferDetails o = once.get(0);
        return join(d.getProductId(), d.getName(), o.getFormattedPrice(),
            String.valueOf(o.getPriceAmountMicros()), o.getPriceCurrencyCode(), "", o.getOfferToken());
    }

    // Purchases

    private static void onPurchasesUpdated(BillingResult result, List<Purchase> purchases) {
        final int id = purchaseRequest;
        purchaseRequest = 0;
        int code = result.getResponseCode();
        if (code == BillingClient.BillingResponseCode.USER_CANCELED) {
            if (id != 0) answer(id, "cancelled\n");
            return;
        }
        if (code != BillingClient.BillingResponseCode.OK || purchases == null || purchases.isEmpty()) {
            // A purchase can also finish later (a pending payment clearing) with no sheet open;
            // restore picks those up.
            if (id != 0) answer(id, error(result));
            return;
        }
        final Purchase purchase = purchases.get(0);
        if (purchase.getPurchaseState() == Purchase.PurchaseState.PENDING) {
            if (id != 0) answer(id, "pending\n");
            return;
        }
        if (purchase.getPurchaseState() != Purchase.PurchaseState.PURCHASED) {
            if (id != 0) answer(id, "cancelled\n");
            return;
        }
        // The buyer has paid: say so now. If acknowledging fails, the launch check (restore)
        // tries again before Play's three days are up.
        if (id != 0) answer(id, "purchased\n" + record(purchase) + "\n");
        acknowledge(purchase);
    }

    /** Play refunds purchases that aren't acknowledged within three days. */
    private static void acknowledge(Purchase purchase) {
        if (purchase.isAcknowledged()) return;
        AcknowledgePurchaseParams params = AcknowledgePurchaseParams.newBuilder()
            .setPurchaseToken(purchase.getPurchaseToken())
            .build();
        client.acknowledgePurchase(params, result -> {
            if (result.getResponseCode() != BillingClient.BillingResponseCode.OK) {
                android.util.Log.w("HyuskuiPlayBilling", "acknowledge failed: " + result.getResponseCode());
            }
        });
    }

    private static void owned(final int id, final String type, final StringBuilder out) {
        QueryPurchasesParams params = QueryPurchasesParams.newBuilder().setProductType(type).build();
        client.queryPurchasesAsync(params, (result, purchases) -> {
            if (result.getResponseCode() != BillingClient.BillingResponseCode.OK) {
                answer(id, error(result));
                return;
            }
            for (Purchase p : purchases) {
                if (p.getPurchaseState() != Purchase.PurchaseState.PURCHASED) continue;
                // Acknowledge anything a crash or a cleared pending payment left behind.
                acknowledge(p);
                out.append(record(p)).append('\n');
            }
            if (type.equals(BillingClient.ProductType.SUBS)) {
                owned(id, BillingClient.ProductType.INAPP, out);
            } else {
                answer(id, out.toString());
            }
        });
    }

    /** One line per product in the purchase: product id, then the order id or purchase token. */
    private static String record(Purchase p) {
        String transaction = p.getOrderId() != null ? p.getOrderId() : p.getPurchaseToken();
        StringBuilder out = new StringBuilder();
        for (String product : p.getProducts()) {
            if (out.length() > 0) out.append('\n');
            out.append(join(product, transaction));
        }
        return out.toString();
    }

    // Answers

    private static void answer(final int id, String text) {
        final Retry retry = RETRIES.get(id);
        if (retry != null && retry.left > 0 && whileConnecting(text)) {
            retry.left--;
            new Handler(Looper.getMainLooper()).postDelayed(new Runnable() {
                @Override public void run() {
                    whenReady(retry.activity, id, retry.work);
                }
            }, RETRY_DELAY_MS);
            return;
        }
        RETRIES.remove(id);
        ANSWERS.put(id, text);
    }

    private static String error(BillingResult result) {
        return "error\n" + result.getResponseCode() + "\t" + clean(result.getDebugMessage()) + "\n";
    }

    private static String join(String... fields) {
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < fields.length; i++) {
            if (i > 0) out.append('\t');
            out.append(clean(fields[i]));
        }
        return out.toString();
    }

    private static String clean(String s) {
        return s == null ? "" : s.replace('\t', ' ').replace('\n', ' ');
    }
}
